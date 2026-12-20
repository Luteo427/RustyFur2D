# Записи 652001–653000

[По модулям](README.md) · [Предыдущий том](symbols-0652.md) · [Следующий том](symbols-0654.md)

<a id="sym-652001"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2373 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceHairStrands,NeedSimulationReset)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652002"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2374 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceHairStrands,HasGlobalInterpolation)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652003"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2375 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceHairStrands,NeedRestUpdate)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652004"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2377 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceHairStrands,InitGridSamples)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652005"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2378 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceHairStrands,GetSampleState)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652006"></a>

## UNiagaraDataInterfaceHairStrands::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2380 · function

```
void UNiagaraDataInterfaceHairStrands::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 2380–2794

```
2382 Объявляет — using namespace NDIHairStrandsLocal;
2384 Если (BindingInfo.Name == GetNumStrandsName)
2386   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2387   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetNumStrands)::Bind(this, OutFunc)
2387   Операция — ;
2389 Иначе
2389   Если (BindingInfo.Name == GetStrandSizeName)
2391     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2392     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStrandSize)::Bind(this, OutFunc)
2392     Операция — ;
2394   Иначе
2394     Если (BindingInfo.Name == GetSubStepsName)
2396       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2397       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetSubSteps)::Bind(this, OutFunc)
2397       Операция — ;
2399     Иначе
2399       Если (BindingInfo.Name == GetIterationCountName)
2401         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2402         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetIterationCount)::Bind(this, OutFunc)
2402         Операция — ;
2404       Иначе
2404         Если (BindingInfo.Name == GetGravityVectorName)
2406           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 3)
2407           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetGravityVector)::Bind(this, OutFunc)
2407           Операция — ;
2409         Иначе
2409           Если (BindingInfo.Name == GetGravityPreloadingName)
2411             Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2412             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetGravityPreloading)::Bind(this, OutFunc)
2412             Операция — ;
2414           Иначе
2414             Если (BindingInfo.Name == GetAirDragName)
2416               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2417               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetAirDrag)::Bind(this, OutFunc)
2417               Операция — ;
2419             Иначе
2419               Если (BindingInfo.Name == GetAirVelocityName)
2421                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 3)
2422                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetAirVelocity)::Bind(this, OutFunc)
2422                 Операция — ;
2424               Иначе
2424                 Если (BindingInfo.Name == GetSolveBendName)
2426                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2427                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetSolveBend)::Bind(this, OutFunc)
2427                   Операция — ;
2429                 Иначе
2429                   Если (BindingInfo.Name == GetProjectBendName)
2431                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2432                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetProjectBend)::Bind(this, OutFunc)
2432                     Операция — ;
2434                   Иначе
2434                     Если (BindingInfo.Name == GetBendDampingName)
2436                       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2437                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetBendDamping)::Bind(this, OutFunc)
2437                       Операция — ;
2439                     Иначе
2439                       Если (BindingInfo.Name == GetBendStiffnessName)
2441                         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2442                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetBendStiffness)::Bind(this, OutFunc)
2442                         Операция — ;
2444                       Иначе
2444                         Если (BindingInfo.Name == GetBendScaleName)
2446                           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2447                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetBendScale)::Bind(this, OutFunc)
2447                           Операция — ;
2449                         Иначе
2449                           Если (BindingInfo.Name == GetSolveStretchName)
2451                             Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2452                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetSolveStretch)::Bind(this, OutFunc)
2452                             Операция — ;
2454                           Иначе
2454                             Если (BindingInfo.Name == GetProjectStretchName)
2456                               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2457                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetProjectStretch)::Bind(this, OutFunc)
2457                               Операция — ;
2459                             Иначе
2459                               Если (BindingInfo.Name == GetStretchDampingName)
2461                                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2462                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStretchDamping)::Bind(this, OutFunc)
2462                                 Операция — ;
2464                               Иначе
2464                                 Если (BindingInfo.Name == GetStretchStiffnessName)
2466                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2467                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStretchStiffness)::Bind(this, OutFunc)
2467                                   Операция — ;
2469                                 Иначе
2469                                   Если (BindingInfo.Name == GetStretchScaleName)
2471                                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2472                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStretchScale)::Bind(this, OutFunc)
2472                                     Операция — ;
2474                                   Иначе
2474                                     Если (BindingInfo.Name == GetSolveCollisionName)
2476                                       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2477                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetSolveCollision)::Bind(this, OutFunc)
2477                                       Операция — ;
2479                                     Иначе
2479                                       Если (BindingInfo.Name == GetProjectCollisionName)
2481                                         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2482                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetProjectCollision)::Bind(this, OutFunc)
2482                                         Операция — ;
2484                                       Иначе
2484                                         Если (BindingInfo.Name == GetStaticFrictionName)
2486                                           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2487                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStaticFriction)::Bind(this, OutFunc)
2487                                           Операция — ;
2489                                         Иначе
2489                                           Если (BindingInfo.Name == GetKineticFrictionName)
2491                                             Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2492                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetKineticFriction)::Bind(this, OutFunc)
2492                                             Операция — ;
2494                                           Иначе
2494                                             Если (BindingInfo.Name == GetStrandsViscosityName)
2496                                               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2497                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStrandsViscosity)::Bind(this, OutFunc)
2497                                               Операция — ;
2499                                             Иначе
2499                                               Если (BindingInfo.Name == GetGridDimensionName)
2501                                                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 3)
2502                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetGridDimension)::Bind(this, OutFunc)
2502                                                 Операция — ;
2504                                               Иначе
2504                                                 Если (BindingInfo.Name == GetCollisionRadiusName)
2506                                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2507                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetCollisionRadius)::Bind(this, OutFunc)
2507                                                   Операция — ;
2509                                                 Иначе
2509                                                   Если (BindingInfo.Name == GetRadiusScaleName)
2511                                                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2512                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetRadiusScale)::Bind(this, OutFunc)
2512                                                     Операция — ;
2514                                                   Иначе
2514                                                     Если (BindingInfo.Name == GetStrandsDensityName)
2516                                                       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2517                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStrandsDensity)::Bind(this, OutFunc)
2517                                                       Операция — ;
2519                                                     Иначе
2519                                                       Если (BindingInfo.Name == GetTimeDilationName)
2521                                                         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2522                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetTimeDilation)::Bind(this, OutFunc)
2522                                                         Операция — ;
2524                                                       Иначе
2524                                                         Если (BindingInfo.Name == GetStrandsSmoothingName)
2526                                                           Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2527                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStrandsSmoothing)::Bind(this, OutFunc)
2527                                                           Операция — ;
2529                                                         Иначе
2529                                                           Если (BindingInfo.Name == GetStrandsThicknessName)
2531                                                             Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2532                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetStrandsThickness)::Bind(this, OutFunc)
2532                                                             Операция — ;
2534                                                           Иначе
2534                                                             Если (BindingInfo.Name == GetThicknessScaleName)
2536                                                               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2537                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetThicknessScale)::Bind(this, OutFunc)
2537                                                               Операция — ;
2539                                                             Иначе
2539                                                               Если (BindingInfo.Name == GetWorldTransformName)
2541                                                                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 16)
2542                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetWorldTransform)::Bind(this, OutFunc)
2542                                                                 Операция — ;
2544                                                               Иначе
2544                                                                 Если (BindingInfo.Name == GetWorldInverseName)
2546                                                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 16)
2547                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetWorldInverse)::Bind(this, OutFunc)
2547                                                                   Операция — ;
2549                                                                 Иначе
2549                                                                   Если (BindingInfo.Name == GetPointPositionName)
2551                                                                     Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2552                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetPointPosition)::Bind(this, OutFunc)
2552                                                                     Операция — ;
2554                                                                   Иначе
2554                                                                     Если (BindingInfo.Name == ComputeNodePositionName)
2556                                                                       Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2557                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeNodePosition)::Bind(this, OutFunc)
2557                                                                       Операция — ;
2559                                                                     Иначе
2559                                                                       Если (BindingInfo.Name == ComputeNodeOrientationName)
2561                                                                         Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 4)
2562                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeNodeOrientation)::Bind(this, OutFunc)
2562                                                                         Операция — ;
2564                                                                       Иначе
2564                                                                         Если (BindingInfo.Name == ComputeNodeMassName)
2566                                                                           Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 1)
2567                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeNodeMass)::Bind(this, OutFunc)
2567                                                                           Операция — ;
2569                                                                         Иначе
2569                                                                           Если (BindingInfo.Name == ComputeNodeInertiaName)
2571                                                                             Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 3)
2572                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeNodeInertia)::Bind(this, OutFunc)
2572                                                                             Операция — ;
2574                                                                           Иначе
2574                                                                             Если (BindingInfo.Name == ComputeEdgeLengthName)
2576                                                                               Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 1)
2577                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeEdgeLength)::Bind(this, OutFunc)
2577                                                                               Операция — ;
2579                                                                             Иначе
2579                                                                               Если (BindingInfo.Name == ComputeEdgeRotationName)
2581                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 4)
2582                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeEdgeRotation)::Bind(this, OutFunc)
2582                                                                                 Операция — ;
2584                                                                               Иначе
2584                                                                                 Если (BindingInfo.Name == ComputeRestPositionName)
2586                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 3)
2587                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeRestPosition)::Bind(this, OutFunc)
2587                                                                                   Операция — ;
2589                                                                                 Иначе
2589                                                                                   Если (BindingInfo.Name == ComputeRestOrientationName)
2591                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 4)
2592                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeRestOrientation)::Bind(this, OutFunc)
2592                                                                                     Операция — ;
2594                                                                                   Иначе
2594                                                                                     Если (BindingInfo.Name == ComputeLocalStateName)
2596                                                                                       Вызывает check(BindingInfo.GetNumInputs() == 8 && BindingInfo.GetNumOutputs() == 7)
2597                                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeLocalState)::Bind(this, OutFunc)
2597                                                                                       Операция — ;
2599                                                                                     Иначе
2599                                                                                       Если (BindingInfo.Name == AttachNodePositionName)
2601                                                                                         Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 3)
2602                                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, AttachNodePosition)::Bind(this, OutFunc)
2602                                                                                         Операция — ;
2604                                                                                       Иначе
2604                                                                                         Если (BindingInfo.Name == AttachNodeOrientationName)
2606                                                                                           Вызывает check(BindingInfo.GetNumInputs() == 5 && BindingInfo.GetNumOutputs() == 4)
2607                                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, AttachNodeOrientation)::Bind(this, OutFunc)
2607                                                                                           Операция — ;
2609                                                                                         Иначе
2609                                                                                           Если (BindingInfo.Name == AttachNodeStateName)
2611                                                                                             Вызывает check(BindingInfo.GetNumInputs() == 8 && BindingInfo.GetNumOutputs() == 7)
2612                                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, AttachNodeState)::Bind(this, OutFunc)
2612                                                                                             Операция — ;
2614                                                                                           Иначе
2614                                                                                             Если (BindingInfo.Name == UpdateNodeStateName)
2616                                                                                               Вызывает check(BindingInfo.GetNumInputs() == 11 && BindingInfo.GetNumOutputs() == 7)
2617                                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, UpdateNodeState)::Bind(this, OutFunc)
2617                                                                                               Операция — ;
2619                                                                                             Иначе
2619                                                                                               Если (BindingInfo.Name == UpdatePointPositionName)
2621                                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 7 && BindingInfo.GetNumOutputs() == 1)
2622                                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, UpdatePointPosition)::Bind(this, OutFunc)
2622                                                                                                 Операция — ;
2624                                                                                               Иначе
2624                                                                                                 Если (BindingInfo.Name == ResetPointPositionName)
2626                                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2627                                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ResetPointPosition)::Bind(this, OutFunc)
2627                                                                                                   Операция — ;
2629                                                                                                 Иначе
2629                                                                                                   Если (BindingInfo.Name == AdvectNodePositionName)
2631                                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 16 && BindingInfo.GetNumOutputs() == 6)
2632                                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, AdvectNodePosition)::Bind(this, OutFunc)
2632                                                                                                     Операция — ;
2634                                                                                                   Иначе
2634                                                                                                     Если (BindingInfo.Name == AdvectNodeOrientationName)
2636                                                                                                       Вызывает check(BindingInfo.GetNumInputs() == 19 && BindingInfo.GetNumOutputs() == 7)
2637                                                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, AdvectNodeOrientation)::Bind(this, OutFunc)
2637                                                                                                       Операция — ;
2639                                                                                                     Иначе
2639                                                                                                       Если (BindingInfo.Name == UpdateLinearVelocityName)
2641                                                                                                         Вызывает check(BindingInfo.GetNumInputs() == 8 && BindingInfo.GetNumOutputs() == 3)
2642                                                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, UpdateLinearVelocity)::Bind(this, OutFunc)
2642                                                                                                         Операция — ;
2644                                                                                                       Иначе
2644                                                                                                         Если (BindingInfo.Name == UpdateAngularVelocityName)
2646                                                                                                           Вызывает check(BindingInfo.GetNumInputs() == 10 && BindingInfo.GetNumOutputs() == 3)
2647                                                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, UpdateAngularVelocity)::Bind(this, OutFunc)
2647                                                                                                           Операция — ;
2649                                                                                                         Иначе
2649                                                                                                           Если (BindingInfo.Name == GetBoundingBoxName)
2651                                                                                                             Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 6)
2652                                                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetBoundingBox)::Bind(this, OutFunc)
2652                                                                                                             Операция — ;
2654                                                                                                           Иначе
2654                                                                                                             Если (BindingInfo.Name == ResetBoundingBoxName)
2656                                                                                                               Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2657                                                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ResetBoundingBox)::Bind(this, OutFunc)
2657                                                                                                               Операция — ;
2659                                                                                                             Иначе
2659                                                                                                               Если (BindingInfo.Name == BuildBoundingBoxName)
2661                                                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
2662                                                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, BuildBoundingBox)::Bind(this, OutFunc)
2662                                                                                                                 Операция — ;
2664                                                                                                               Иначе
2664                                                                                                                 Если (BindingInfo.Name == SetupDistanceSpringMaterialName)
2666                                                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 7 && BindingInfo.GetNumOutputs() == 3)
2667                                                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SetupDistanceSpringMaterial)::Bind(this, OutFunc)
2667                                                                                                                   Операция — ;
2669                                                                                                                 Иначе
2669                                                                                                                   Если (BindingInfo.Name == SolveDistanceSpringMaterialName)
2671                                                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 9 && BindingInfo.GetNumOutputs() == 1)
2672                                                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveDistanceSpringMaterial)::Bind(this, OutFunc)
2672                                                                                                                     Операция — ;
2674                                                                                                                   Иначе
2674                                                                                                                     Если (BindingInfo.Name == ProjectDistanceSpringMaterialName)
2676                                                                                                                       Вызывает check(BindingInfo.GetNumInputs() == 7 && BindingInfo.GetNumOutputs() == 3)
2677                                                                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectDistanceSpringMaterial)::Bind(this, OutFunc)
2677                                                                                                                       Операция — ;
2679                                                                                                                     Иначе
2679                                                                                                                       Если (BindingInfo.Name == SetupAngularSpringMaterialName)
2681                                                                                                                         Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 5)
2682                                                                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SetupAngularSpringMaterial)::Bind(this, OutFunc)
2682                                                                                                                         Операция — ;
2684                                                                                                                       Иначе
2684                                                                                                                         Если (BindingInfo.Name == SolveAngularSpringMaterialName)
2686                                                                                                                           Вызывает check(BindingInfo.GetNumInputs() == 13 && BindingInfo.GetNumOutputs() == 3)
2687                                                                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveAngularSpringMaterial)::Bind(this, OutFunc)
2687                                                                                                                           Операция — ;
2689                                                                                                                         Иначе
2689                                                                                                                           Если (BindingInfo.Name == ProjectAngularSpringMaterialName)
2691                                                                                                                             Вызывает check(BindingInfo.GetNumInputs() == 9 && BindingInfo.GetNumOutputs() == 3)
2692                                                                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectAngularSpringMaterial)::Bind(this, OutFunc)
2692                                                                                                                             Операция — ;
2694                                                                                                                           Иначе
2694                                                                                                                             Если (BindingInfo.Name == SetupStretchRodMaterialName)
2696                                                                                                                               Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 5)
2697                                                                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SetupStretchRodMaterial)::Bind(this, OutFunc)
2697                                                                                                                               Операция — ;
2699                                                                                                                             Иначе
2699                                                                                                                               Если (BindingInfo.Name == SolveStretchRodMaterialName)
2701                                                                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 10 && BindingInfo.GetNumOutputs() == 3)
2702                                                                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveStretchRodMaterial)::Bind(this, OutFunc)
2702                                                                                                                                 Операция — ;
2704                                                                                                                               Иначе
2704                                                                                                                                 Если (BindingInfo.Name == ProjectStretchRodMaterialName)
2706                                                                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 3)
2707                                                                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectStretchRodMaterial)::Bind(this, OutFunc)
2707                                                                                                                                   Операция — ;
2709                                                                                                                                 Иначе
2709                                                                                                                                   Если (BindingInfo.Name == SetupBendRodMaterialName)
2711                                                                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 5)
2712                                                                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SetupBendRodMaterial)::Bind(this, OutFunc)
2712                                                                                                                                     Операция — ;
2714                                                                                                                                   Иначе
2714                                                                                                                                     Если (BindingInfo.Name == SolveBendRodMaterialName)
2716                                                                                                                                       Вызывает check(BindingInfo.GetNumInputs() == 14 && BindingInfo.GetNumOutputs() == 3)
2717                                                                                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveBendRodMaterial)::Bind(this, OutFunc)
2717                                                                                                                                       Операция — ;
2719                                                                                                                                     Иначе
2719                                                                                                                                       Если (BindingInfo.Name == ProjectBendRodMaterialName)
2721                                                                                                                                         Вызывает check(BindingInfo.GetNumInputs() == 10 && BindingInfo.GetNumOutputs() == 4)
2722                                                                                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectBendRodMaterial)::Bind(this, OutFunc)
2722                                                                                                                                         Операция — ;
2724                                                                                                                                       Иначе
2724                                                                                                                                         Если (BindingInfo.Name == SolveHardCollisionConstraintName)
2726                                                                                                                                           Вызывает check(BindingInfo.GetNumInputs() == 15 && BindingInfo.GetNumOutputs() == 3)
2727                                                                                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveHardCollisionConstraint)::Bind(this, OutFunc)
2727                                                                                                                                           Операция — ;
2729                                                                                                                                         Иначе
2729                                                                                                                                           Если (BindingInfo.Name == ProjectHardCollisionConstraintName)
2731                                                                                                                                             Вызывает check(BindingInfo.GetNumInputs() == 15 && BindingInfo.GetNumOutputs() == 3)
2732                                                                                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectHardCollisionConstraint)::Bind(this, OutFunc)
2732                                                                                                                                             Операция — ;
2734                                                                                                                                           Иначе
2734                                                                                                                                             Если (BindingInfo.Name == SolveSoftCollisionConstraintName)
2736                                                                                                                                               Вызывает check(BindingInfo.GetNumInputs() == 21 && BindingInfo.GetNumOutputs() == 3)
2737                                                                                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SolveSoftCollisionConstraint)::Bind(this, OutFunc)
2737                                                                                                                                               Операция — ;
2739                                                                                                                                             Иначе
2739                                                                                                                                               Если (BindingInfo.Name == ProjectSoftCollisionConstraintName)
2741                                                                                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 16 && BindingInfo.GetNumOutputs() == 3)
2742                                                                                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ProjectSoftCollisionConstraint)::Bind(this, OutFunc)
2742                                                                                                                                                 Операция — ;
2744                                                                                                                                               Иначе
2744                                                                                                                                                 Если (BindingInfo.Name == SetupSoftCollisionConstraintName)
2746                                                                                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 5)
2747                                                                                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, SetupSoftCollisionConstraint)::Bind(this, OutFunc)
2747                                                                                                                                                   Операция — ;
2749                                                                                                                                                 Иначе
2749                                                                                                                                                   Если (BindingInfo.Name == ComputeEdgeDirectionName)
2751                                                                                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 16 && BindingInfo.GetNumOutputs() == 3)
2752                                                                                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeEdgeDirection)::Bind(this, OutFunc)
2752                                                                                                                                                     Операция — ;
2754                                                                                                                                                   Иначе
2754                                                                                                                                                     Если (BindingInfo.Name == UpdateMaterialFrameName)
2756                                                                                                                                                       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 4)
2757                                                                                                                                                       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, UpdateMaterialFrame)::Bind(this, OutFunc)
2757                                                                                                                                                       Операция — ;
2759                                                                                                                                                     Иначе
2759                                                                                                                                                       Если (BindingInfo.Name == ComputeMaterialFrameName)
2761                                                                                                                                                         Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 4)
2762                                                                                                                                                         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeMaterialFrame)::Bind(this, OutFunc)
2762                                                                                                                                                         Операция — ;
2764                                                                                                                                                       Иначе
2764                                                                                                                                                         Если (BindingInfo.Name == ComputeAirDragForceName)
2766                                                                                                                                                           Вызывает check(BindingInfo.GetNumInputs() == 14 && BindingInfo.GetNumOutputs() == 6)
2767                                                                                                                                                           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, ComputeAirDragForce)::Bind(this, OutFunc)
2767                                                                                                                                                           Операция — ;
2769                                                                                                                                                         Иначе
2769                                                                                                                                                           Если (BindingInfo.Name == InitGridSamplesName)
2771                                                                                                                                                             Вызывает check(BindingInfo.GetNumInputs() == 9 && BindingInfo.GetNumOutputs() == 8)
2772                                                                                                                                                             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, InitGridSamples)::Bind(this, OutFunc)
2772                                                                                                                                                             Операция — ;
2774                                                                                                                                                           Иначе
2774                                                                                                                                                             Если (BindingInfo.Name == GetSampleStateName)
2776                                                                                                                                                               Вызывает check(BindingInfo.GetNumInputs() == 15 && BindingInfo.GetNumOutputs() == 6)
2777                                                                                                                                                               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, GetSampleState)::Bind(this, OutFunc)
2777                                                                                                                                                               Операция — ;
2779                                                                                                                                                             Иначе
2779                                                                                                                                                               Если (BindingInfo.Name == NeedSimulationResetName)
2781                                                                                                                                                                 Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2782                                                                                                                                                                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, NeedSimulationReset)::Bind(this, OutFunc)
2782                                                                                                                                                                 Операция — ;
2784                                                                                                                                                               Иначе
2784                                                                                                                                                                 Если (BindingInfo.Name == HasGlobalInterpolationName)
2786                                                                                                                                                                   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2787                                                                                                                                                                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, HasGlobalInterpolation)::Bind(this, OutFunc)
2787                                                                                                                                                                   Операция — ;
2789                                                                                                                                                                 Иначе
2789                                                                                                                                                                   Если (BindingInfo.Name == NeedRestUpdateName)
2791                                                                                                                                                                     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2792                                                                                                                                                                     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceHairStrands, NeedRestUpdate)::Bind(this, OutFunc)
2792                                                                                                                                                                     Операция — ;
```

<a id="sym-652007"></a>

## WriteTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2796 · function

```
void WriteTransform(const FMatrix & ToWrite,FVectorVMExternalFunctionContext & Context)
```

AST · строки 2796–2834

```
2798 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out00(Context);
2799 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out01(Context);
2800 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out02(Context);
2801 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out03(Context);
2802 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out04(Context);
2803 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out05(Context);
2804 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out06(Context);
2805 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out07(Context);
2806 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out08(Context);
2807 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out09(Context);
2808 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out10(Context);
2809 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out11(Context);
2810 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out12(Context);
2811 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out13(Context);
2812 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out14(Context);
2813 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> Out15(Context);
2815 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
2817   Записывает в *Out00.GetDest() значение ToWrite.M[0][0]
2817   Вызывает Out00.Advance()
2818   Записывает в *Out01.GetDest() значение ToWrite.M[0][1]
2818   Вызывает Out01.Advance()
2819   Записывает в *Out02.GetDest() значение ToWrite.M[0][2]
2819   Вызывает Out02.Advance()
2820   Записывает в *Out03.GetDest() значение ToWrite.M[0][3]
2820   Вызывает Out03.Advance()
2821   Записывает в *Out04.GetDest() значение ToWrite.M[1][0]
2821   Вызывает Out04.Advance()
2822   Записывает в *Out05.GetDest() значение ToWrite.M[1][1]
2822   Вызывает Out05.Advance()
2823   Записывает в *Out06.GetDest() значение ToWrite.M[1][2]
2823   Вызывает Out06.Advance()
2824   Записывает в *Out07.GetDest() значение ToWrite.M[1][3]
2824   Вызывает Out07.Advance()
2825   Записывает в *Out08.GetDest() значение ToWrite.M[2][0]
2825   Вызывает Out08.Advance()
2826   Записывает в *Out09.GetDest() значение ToWrite.M[2][1]
2826   Вызывает Out09.Advance()
2827   Записывает в *Out10.GetDest() значение ToWrite.M[2][2]
2827   Вызывает Out10.Advance()
2828   Записывает в *Out11.GetDest() значение ToWrite.M[2][3]
2828   Вызывает Out11.Advance()
2829   Записывает в *Out12.GetDest() значение ToWrite.M[3][0]
2829   Вызывает Out12.Advance()
2830   Записывает в *Out13.GetDest() значение ToWrite.M[3][1]
2830   Вызывает Out13.Advance()
2831   Записывает в *Out14.GetDest() значение ToWrite.M[3][2]
2831   Вызывает Out14.Advance()
2832   Записывает в *Out15.GetDest() значение ToWrite.M[3][3]
2832   Вызывает Out15.Advance()
```

<a id="sym-652008"></a>

## UNiagaraDataInterfaceHairStrands::GetNumStrands

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2836 · function

```
void UNiagaraDataInterfaceHairStrands::GetNumStrands(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2836–2845

```
2838 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2839 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutNumStrands(Context);
2841 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2843   Записывает в *OutNumStrands.GetDestAndAdvance() значение InstData->NumStrands
```

<a id="sym-652009"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2847 · function

```
void UNiagaraDataInterfaceHairStrands::GetStrandSize(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2847–2856

```
2849 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2850 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutStrandSize(Context);
2852 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2854   Записывает в *OutStrandSize.GetDestAndAdvance() значение InstData->StrandsSize
```

<a id="sym-652010"></a>

## UNiagaraDataInterfaceHairStrands::GetSubSteps

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2858 · function

```
void UNiagaraDataInterfaceHairStrands::GetSubSteps(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2858–2867

```
2860 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2861 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutSubSteps(Context);
2863 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2865   Записывает в *OutSubSteps.GetDestAndAdvance() значение InstData->SubSteps
```

<a id="sym-652011"></a>

## UNiagaraDataInterfaceHairStrands::GetIterationCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2869 · function

```
void UNiagaraDataInterfaceHairStrands::GetIterationCount(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2869–2878

```
2871 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2872 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutIterationCount(Context);
2874 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2876   Записывает в *OutIterationCount.GetDestAndAdvance() значение InstData->IterationCount
```

<a id="sym-652012"></a>

## UNiagaraDataInterfaceHairStrands::GetGravityVector

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2880 · function

```
void UNiagaraDataInterfaceHairStrands::GetGravityVector(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2880–2893

```
2882 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2883 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGravityVectorX(Context);
2884 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGravityVectorY(Context);
2885 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGravityVectorZ(Context);
2887 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2889   Записывает в *OutGravityVectorX.GetDestAndAdvance() значение InstData->GravityVector.X
2890   Записывает в *OutGravityVectorY.GetDestAndAdvance() значение InstData->GravityVector.Y
2891   Записывает в *OutGravityVectorZ.GetDestAndAdvance() значение InstData->GravityVector.Z
```

<a id="sym-652013"></a>

## UNiagaraDataInterfaceHairStrands::GetGravityPreloading

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2895 · function

```
void UNiagaraDataInterfaceHairStrands::GetGravityPreloading(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2895–2904

```
2897 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2898 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGravityPreloading(Context);
2900 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2902   Записывает в *OutGravityPreloading.GetDestAndAdvance() значение InstData->GravityPreloading
```

<a id="sym-652014"></a>

## UNiagaraDataInterfaceHairStrands::GetAirDrag

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2906 · function

```
void UNiagaraDataInterfaceHairStrands::GetAirDrag(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2906–2915

```
2908 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2909 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutAirDrag(Context);
2911 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2913   Записывает в *OutAirDrag.GetDestAndAdvance() значение InstData->AirDrag
```

<a id="sym-652015"></a>

## UNiagaraDataInterfaceHairStrands::GetAirVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2917 · function

```
void UNiagaraDataInterfaceHairStrands::GetAirVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2917–2930

```
2919 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2920 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutAirVelocityX(Context);
2921 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutAirVelocityY(Context);
2922 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutAirVelocityZ(Context);
2924 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2926   Записывает в *OutAirVelocityX.GetDestAndAdvance() значение InstData->AirVelocity.X
2927   Записывает в *OutAirVelocityY.GetDestAndAdvance() значение InstData->AirVelocity.Y
2928   Записывает в *OutAirVelocityZ.GetDestAndAdvance() значение InstData->AirVelocity.Z
```

<a id="sym-652016"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveBend

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2932 · function

```
void UNiagaraDataInterfaceHairStrands::GetSolveBend(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2932–2941

```
2934 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2935 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutSolveBend(Context);
2937 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2939   Записывает в *OutSolveBend.GetDestAndAdvance() значение InstData->SolveBend
```

<a id="sym-652017"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectBend

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2943 · function

```
void UNiagaraDataInterfaceHairStrands::GetProjectBend(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2943–2952

```
2945 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2946 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutProjectBend(Context);
2948 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2950   Записывает в *OutProjectBend.GetDestAndAdvance() значение InstData->ProjectBend
```

<a id="sym-652018"></a>

## UNiagaraDataInterfaceHairStrands::GetBendDamping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2954 · function

```
void UNiagaraDataInterfaceHairStrands::GetBendDamping(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2954–2963

```
2956 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2957 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutBendDamping(Context);
2959 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2961   Записывает в *OutBendDamping.GetDestAndAdvance() значение InstData->BendDamping
```

<a id="sym-652019"></a>

## UNiagaraDataInterfaceHairStrands::GetBendStiffness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2965 · function

```
void UNiagaraDataInterfaceHairStrands::GetBendStiffness(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2965–2974

```
2967 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2968 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutBendStiffness(Context);
2970 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2972   Записывает в *OutBendStiffness.GetDestAndAdvance() значение InstData->BendStiffness
```

<a id="sym-652020"></a>

## UNiagaraDataInterfaceHairStrands::GetBendScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2976 · function

```
void UNiagaraDataInterfaceHairStrands::GetBendScale(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2976–2977

```
2977 Пустое тело функции.
```

<a id="sym-652021"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveStretch

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2979 · function

```
void UNiagaraDataInterfaceHairStrands::GetSolveStretch(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2979–2988

```
2981 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2982 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutSolveStretch(Context);
2984 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2986   Записывает в *OutSolveStretch.GetDestAndAdvance() значение InstData->SolveStretch
```

<a id="sym-652022"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectStretch

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 2990 · function

```
void UNiagaraDataInterfaceHairStrands::GetProjectStretch(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2990–2999

```
2992 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
2993 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutProjectStretch(Context);
2995 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
2997   Записывает в *OutProjectStretch.GetDestAndAdvance() значение InstData->ProjectStretch
```

<a id="sym-652023"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchDamping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3001 · function

```
void UNiagaraDataInterfaceHairStrands::GetStretchDamping(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3001–3010

```
3003 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3004 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStretchDamping(Context);
3006 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3008   Записывает в *OutStretchDamping.GetDestAndAdvance() значение InstData->StretchDamping
```

<a id="sym-652024"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchStiffness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3012 · function

```
void UNiagaraDataInterfaceHairStrands::GetStretchStiffness(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3012–3021

```
3014 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3015 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStretchStiffness(Context);
3017 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3019   Записывает в *OutStretchStiffness.GetDestAndAdvance() значение InstData->StretchStiffness
```

<a id="sym-652025"></a>

## UNiagaraDataInterfaceHairStrands::GetStretchScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3023 · function

```
void UNiagaraDataInterfaceHairStrands::GetStretchScale(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3023–3025

```
3024 Пустое тело функции.
```

<a id="sym-652026"></a>

## UNiagaraDataInterfaceHairStrands::GetSolveCollision

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3028 · function

```
void UNiagaraDataInterfaceHairStrands::GetSolveCollision(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3028–3037

```
3030 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3031 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutSolveCollision(Context);
3033 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3035   Записывает в *OutSolveCollision.GetDestAndAdvance() значение InstData->SolveCollision
```

<a id="sym-652027"></a>

## UNiagaraDataInterfaceHairStrands::GetProjectCollision

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3039 · function

```
void UNiagaraDataInterfaceHairStrands::GetProjectCollision(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3039–3048

```
3041 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3042 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutProjectCollision(Context);
3044 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3046   Записывает в *OutProjectCollision.GetDestAndAdvance() значение InstData->ProjectCollision
```

<a id="sym-652028"></a>

## UNiagaraDataInterfaceHairStrands::GetStaticFriction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3050 · function

```
void UNiagaraDataInterfaceHairStrands::GetStaticFriction(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3050–3059

```
3052 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3053 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStaticFriction(Context);
3055 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3057   Записывает в *OutStaticFriction.GetDestAndAdvance() значение InstData->StaticFriction
```

<a id="sym-652029"></a>

## UNiagaraDataInterfaceHairStrands::GetKineticFriction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3061 · function

```
void UNiagaraDataInterfaceHairStrands::GetKineticFriction(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3061–3070

```
3063 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3064 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutKineticFriction(Context);
3066 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3068   Записывает в *OutKineticFriction.GetDestAndAdvance() значение InstData->KineticFriction
```

<a id="sym-652030"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsViscosity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3072 · function

```
void UNiagaraDataInterfaceHairStrands::GetStrandsViscosity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3072–3081

```
3074 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3075 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStrandsViscosity(Context);
3077 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3079   Записывает в *OutStrandsViscosity.GetDestAndAdvance() значение InstData->StrandsViscosity
```

<a id="sym-652031"></a>

## UNiagaraDataInterfaceHairStrands::GetGridDimension

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3083 · function

```
void UNiagaraDataInterfaceHairStrands::GetGridDimension(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3083–3096

```
3085 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3086 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGridDimensionX(Context);
3087 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGridDimensionY(Context);
3088 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutGridDimensionZ(Context);
3090 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3092   Записывает в *OutGridDimensionX.GetDestAndAdvance() значение InstData->GridDimension.X
3093   Записывает в *OutGridDimensionY.GetDestAndAdvance() значение InstData->GridDimension.Y
3094   Записывает в *OutGridDimensionZ.GetDestAndAdvance() значение InstData->GridDimension.Z
```

<a id="sym-652032"></a>

## UNiagaraDataInterfaceHairStrands::GetCollisionRadius

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3097 · function

```
void UNiagaraDataInterfaceHairStrands::GetCollisionRadius(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3097–3106

```
3099 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3100 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutCollisionRadius(Context);
3102 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3104   Записывает в *OutCollisionRadius.GetDestAndAdvance() значение InstData->CollisionRadius
```

<a id="sym-652033"></a>

## UNiagaraDataInterfaceHairStrands::GetRadiusScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3108 · function

```
void UNiagaraDataInterfaceHairStrands::GetRadiusScale(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3108–3110

```
3109 Пустое тело функции.
```

<a id="sym-652034"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsSmoothing

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3112 · function

```
void UNiagaraDataInterfaceHairStrands::GetStrandsSmoothing(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3112–3121

```
3114 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3115 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStrandsSmoothing(Context);
3117 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3119   Записывает в *OutStrandsSmoothing.GetDestAndAdvance() значение InstData->StrandsSmoothing
```

<a id="sym-652035"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsDensity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3123 · function

```
void UNiagaraDataInterfaceHairStrands::GetStrandsDensity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3123–3132

```
3125 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3126 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStrandsDensity(Context);
3128 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3130   Записывает в *OutStrandsDensity.GetDestAndAdvance() значение InstData->StrandsDensity
```

<a id="sym-652036"></a>

## UNiagaraDataInterfaceHairStrands::GetTimeDilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3134 · function

```
void UNiagaraDataInterfaceHairStrands::GetTimeDilation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3134–3143

```
3136 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3137 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutTimeDilation(Context);
3139 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3141   Записывает в *OutTimeDilation.GetDestAndAdvance() значение InstData->TimeDilation
```

<a id="sym-652037"></a>

## UNiagaraDataInterfaceHairStrands::GetStrandsThickness

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3145 · function

```
void UNiagaraDataInterfaceHairStrands::GetStrandsThickness(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3145–3154

```
3147 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3148 Объявляет — VectorVM::FExternalFuncRegisterHandler<float> OutStrandsThickness(Context);
3150 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3152   Записывает в *OutStrandsThickness.GetDestAndAdvance() значение InstData->StrandsThickness
```

<a id="sym-652038"></a>

## UNiagaraDataInterfaceHairStrands::GetThicknessScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3156 · function

```
void UNiagaraDataInterfaceHairStrands::GetThicknessScale(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3156–3158

```
3157 Пустое тело функции.
```

<a id="sym-652039"></a>

## UNiagaraDataInterfaceHairStrands::GetWorldTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3160 · function

```
void UNiagaraDataInterfaceHairStrands::GetWorldTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3160–3166

```
3162 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3163 Объявляет — FMatrix WorldTransform = InstData->WorldTransform.ToMatrixWithScale();
3165 Вызывает WriteTransform(WorldTransform, Context)
```

<a id="sym-652040"></a>

## UNiagaraDataInterfaceHairStrands::GetWorldInverse

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3168 · function

```
void UNiagaraDataInterfaceHairStrands::GetWorldInverse(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3168–3174

```
3170 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3171 Объявляет — FMatrix WorldInverse = InstData->WorldTransform.ToMatrixWithScale().Inverse();
3173 Вызывает WriteTransform(WorldInverse, Context)
```

<a id="sym-652041"></a>

## UNiagaraDataInterfaceHairStrands::GetBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3176 · function

```
void UNiagaraDataInterfaceHairStrands::GetBoundingBox(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3176–3179

```
3177 Пустое тело функции.
```

<a id="sym-652042"></a>

## UNiagaraDataInterfaceHairStrands::ResetBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3181 · function

```
void UNiagaraDataInterfaceHairStrands::ResetBoundingBox(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3181–3184

```
3182 Пустое тело функции.
```

<a id="sym-652043"></a>

## UNiagaraDataInterfaceHairStrands::BuildBoundingBox

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3186 · function

```
void UNiagaraDataInterfaceHairStrands::BuildBoundingBox(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3186–3189

```
3187 Пустое тело функции.
```

<a id="sym-652044"></a>

## UNiagaraDataInterfaceHairStrands::GetPointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3191 · function

```
void UNiagaraDataInterfaceHairStrands::GetPointPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3191–3194

```
3192 Пустое тело функции.
```

<a id="sym-652045"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3196 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeNodePosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3196–3199

```
3197 Пустое тело функции.
```

<a id="sym-652046"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3201 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3201–3204

```
3202 Пустое тело функции.
```

<a id="sym-652047"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeMass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3206 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeNodeMass(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3206–3209

```
3207 Пустое тело функции.
```

<a id="sym-652048"></a>

## UNiagaraDataInterfaceHairStrands::ComputeNodeInertia

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3211 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeNodeInertia(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3211–3214

```
3212 Пустое тело функции.
```

<a id="sym-652049"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeLength

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3216 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeEdgeLength(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3216–3219

```
3217 Пустое тело функции.
```

<a id="sym-652050"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeRotation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3221 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeEdgeRotation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3221–3224

```
3222 Пустое тело функции.
```

<a id="sym-652051"></a>

## UNiagaraDataInterfaceHairStrands::ComputeRestPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3226 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeRestPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3226–3229

```
3227 Пустое тело функции.
```

<a id="sym-652052"></a>

## UNiagaraDataInterfaceHairStrands::ComputeRestOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3231 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeRestOrientation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3231–3234

```
3232 Пустое тело функции.
```

<a id="sym-652053"></a>

## UNiagaraDataInterfaceHairStrands::ComputeLocalState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3236 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeLocalState(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3236–3239

```
3237 Пустое тело функции.
```

<a id="sym-652054"></a>

## UNiagaraDataInterfaceHairStrands::UpdatePointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3241 · function

```
void UNiagaraDataInterfaceHairStrands::UpdatePointPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3241–3244

```
3242 Пустое тело функции.
```

<a id="sym-652055"></a>

## UNiagaraDataInterfaceHairStrands::ResetPointPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3246 · function

```
void UNiagaraDataInterfaceHairStrands::ResetPointPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3246–3249

```
3247 Пустое тело функции.
```

<a id="sym-652056"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3251 · function

```
void UNiagaraDataInterfaceHairStrands::AttachNodePosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3251–3254

```
3252 Пустое тело функции.
```

<a id="sym-652057"></a>

## UNiagaraDataInterfaceHairStrands::EvalSkinnedPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3256 · function

```
void UNiagaraDataInterfaceHairStrands::EvalSkinnedPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3256–3259

```
3257 Пустое тело функции.
```

<a id="sym-652058"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3261 · function

```
void UNiagaraDataInterfaceHairStrands::AttachNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3261–3264

```
3262 Пустое тело функции.
```

<a id="sym-652059"></a>

## UNiagaraDataInterfaceHairStrands::AttachNodeState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3266 · function

```
void UNiagaraDataInterfaceHairStrands::AttachNodeState(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3266–3269

```
3267 Пустое тело функции.
```

<a id="sym-652060"></a>

## UNiagaraDataInterfaceHairStrands::UpdateNodeState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3271 · function

```
void UNiagaraDataInterfaceHairStrands::UpdateNodeState(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3271–3274

```
3272 Пустое тело функции.
```

<a id="sym-652061"></a>

## UNiagaraDataInterfaceHairStrands::AdvectNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3276 · function

```
void UNiagaraDataInterfaceHairStrands::AdvectNodePosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3276–3279

```
3277 Пустое тело функции.
```

<a id="sym-652062"></a>

## UNiagaraDataInterfaceHairStrands::AdvectNodeOrientation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3281 · function

```
void UNiagaraDataInterfaceHairStrands::AdvectNodeOrientation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3281–3284

```
3282 Пустое тело функции.
```

<a id="sym-652063"></a>

## UNiagaraDataInterfaceHairStrands::UpdateLinearVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3286 · function

```
void UNiagaraDataInterfaceHairStrands::UpdateLinearVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3286–3289

```
3287 Пустое тело функции.
```

<a id="sym-652064"></a>

## UNiagaraDataInterfaceHairStrands::UpdateAngularVelocity

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3291 · function

```
void UNiagaraDataInterfaceHairStrands::UpdateAngularVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3291–3294

```
3292 Пустое тело функции.
```

<a id="sym-652065"></a>

## UNiagaraDataInterfaceHairStrands::SetupDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3296 · function

```
void UNiagaraDataInterfaceHairStrands::SetupDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3296–3299

```
3297 Пустое тело функции.
```

<a id="sym-652066"></a>

## UNiagaraDataInterfaceHairStrands::SolveDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3301 · function

```
void UNiagaraDataInterfaceHairStrands::SolveDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3301–3304

```
3302 Пустое тело функции.
```

<a id="sym-652067"></a>

## UNiagaraDataInterfaceHairStrands::ProjectDistanceSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3306 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectDistanceSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3306–3309

```
3307 Пустое тело функции.
```

<a id="sym-652068"></a>

## UNiagaraDataInterfaceHairStrands::SetupAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3311 · function

```
void UNiagaraDataInterfaceHairStrands::SetupAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3311–3314

```
3312 Пустое тело функции.
```

<a id="sym-652069"></a>

## UNiagaraDataInterfaceHairStrands::SolveAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3316 · function

```
void UNiagaraDataInterfaceHairStrands::SolveAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3316–3319

```
3317 Пустое тело функции.
```

<a id="sym-652070"></a>

## UNiagaraDataInterfaceHairStrands::ProjectAngularSpringMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3321 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectAngularSpringMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3321–3324

```
3322 Пустое тело функции.
```

<a id="sym-652071"></a>

## UNiagaraDataInterfaceHairStrands::SetupStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3327 · function

```
void UNiagaraDataInterfaceHairStrands::SetupStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3327–3330

```
3328 Пустое тело функции.
```

<a id="sym-652072"></a>

## UNiagaraDataInterfaceHairStrands::SolveStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3332 · function

```
void UNiagaraDataInterfaceHairStrands::SolveStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3332–3335

```
3333 Пустое тело функции.
```

<a id="sym-652073"></a>

## UNiagaraDataInterfaceHairStrands::ProjectStretchRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3337 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectStretchRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3337–3340

```
3338 Пустое тело функции.
```

<a id="sym-652074"></a>

## UNiagaraDataInterfaceHairStrands::SetupBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3342 · function

```
void UNiagaraDataInterfaceHairStrands::SetupBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3342–3345

```
3343 Пустое тело функции.
```

<a id="sym-652075"></a>

## UNiagaraDataInterfaceHairStrands::SolveBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3347 · function

```
void UNiagaraDataInterfaceHairStrands::SolveBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3347–3350

```
3348 Пустое тело функции.
```

<a id="sym-652076"></a>

## UNiagaraDataInterfaceHairStrands::ProjectBendRodMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3352 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectBendRodMaterial(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3352–3355

```
3353 Пустое тело функции.
```

<a id="sym-652077"></a>

## UNiagaraDataInterfaceHairStrands::ComputeEdgeDirection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3357 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeEdgeDirection(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3357–3360

```
3358 Пустое тело функции.
```

<a id="sym-652078"></a>

## UNiagaraDataInterfaceHairStrands::UpdateMaterialFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3362 · function

```
void UNiagaraDataInterfaceHairStrands::UpdateMaterialFrame(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3362–3365

```
3363 Пустое тело функции.
```

<a id="sym-652079"></a>

## UNiagaraDataInterfaceHairStrands::ComputeMaterialFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3367 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeMaterialFrame(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3367–3370

```
3368 Пустое тело функции.
```

<a id="sym-652080"></a>

## UNiagaraDataInterfaceHairStrands::SolveHardCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3372 · function

```
void UNiagaraDataInterfaceHairStrands::SolveHardCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3372–3375

```
3373 Пустое тело функции.
```

<a id="sym-652081"></a>

## UNiagaraDataInterfaceHairStrands::ProjectHardCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3377 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectHardCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3377–3380

```
3378 Пустое тело функции.
```

<a id="sym-652082"></a>

## UNiagaraDataInterfaceHairStrands::SolveSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3382 · function

```
void UNiagaraDataInterfaceHairStrands::SolveSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3382–3385

```
3383 Пустое тело функции.
```

<a id="sym-652083"></a>

## UNiagaraDataInterfaceHairStrands::ProjectSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3387 · function

```
void UNiagaraDataInterfaceHairStrands::ProjectSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3387–3390

```
3388 Пустое тело функции.
```

<a id="sym-652084"></a>

## UNiagaraDataInterfaceHairStrands::SetupSoftCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3391 · function

```
void UNiagaraDataInterfaceHairStrands::SetupSoftCollisionConstraint(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3391–3394

```
3392 Пустое тело функции.
```

<a id="sym-652085"></a>

## UNiagaraDataInterfaceHairStrands::ComputeAirDragForce

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3396 · function

```
void UNiagaraDataInterfaceHairStrands::ComputeAirDragForce(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3396–3399

```
3397 Пустое тело функции.
```

<a id="sym-652086"></a>

## UNiagaraDataInterfaceHairStrands::NeedSimulationReset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3401 · function

```
void UNiagaraDataInterfaceHairStrands::NeedSimulationReset(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3401–3404

```
3402 Пустое тело функции.
```

<a id="sym-652087"></a>

## UNiagaraDataInterfaceHairStrands::InitGridSamples

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3406 · function

```
void UNiagaraDataInterfaceHairStrands::InitGridSamples(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3406–3409

```
3407 Пустое тело функции.
```

<a id="sym-652088"></a>

## UNiagaraDataInterfaceHairStrands::GetSampleState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3411 · function

```
void UNiagaraDataInterfaceHairStrands::GetSampleState(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3411–3414

```
3412 Пустое тело функции.
```

<a id="sym-652089"></a>

## UNiagaraDataInterfaceHairStrands::HasGlobalInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3416 · function

```
void UNiagaraDataInterfaceHairStrands::HasGlobalInterpolation(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3416–3425

```
3418 Объявляет — VectorVM::FUserPtrHandler<FNDIHairStrandsData> InstData(Context);
3419 Объявляет — VectorVM::FExternalFuncRegisterHandler<int32> OutGlobalInterpolation(Context);
3421 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
3423   Записывает в *OutGlobalInterpolation.GetDestAndAdvance() значение InstData->GlobalInterpolation
```

<a id="sym-652090"></a>

## UNiagaraDataInterfaceHairStrands::NeedRestUpdate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3427 · function

```
void UNiagaraDataInterfaceHairStrands::NeedRestUpdate(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3427–3430

```
3428 Пустое тело функции.
```

<a id="sym-652091"></a>

## UNiagaraDataInterfaceHairStrands::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3433 · function

```
bool UNiagaraDataInterfaceHairStrands::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 3433–3501

```
3435 Объявляет — using namespace NDIHairStrandsLocal;
3437 Объявляет — static const TSet<FName> ValidGpuFunctions = { GetStrandSizeName, GetNumStrandsName, GetWorldTransformName, GetWorldInverseName, GetStretchScaleName, GetBendScaleName, GetRadiusScaleName, GetThicknessScaleName, GetPointPositionName, ComputeNodePositionName, ComputeNodeOrientationName, ComputeNodeMassName, ComputeNodeInertiaName, ComputeEdgeLengthName, ComputeEdgeRotationName, ComputeRestPositionName, ComputeRestOrientationName, ComputeLocalStateName, GetLocalVectorName, GetWorldVectorName, AttachNodePositionName, AttachNodeOrientationName, AttachNodeStateName, UpdateNodeStateName, UpdatePointPositionName, ResetPointPositionName, AdvectNodePositionName, AdvectNodeOrientationName, UpdateLinearVelocityName, UpdateAngularVelocityName, GetBoundingBoxName, ResetBoundingBoxName, BuildBoundingBoxName, SetupDistanceSpringMaterialName, SolveDistanceSpringMaterialName, ProjectDistanceSpringMaterialName, SetupAngularSpringMaterialName, SolveAngularSpringMaterialName, ProjectAngularSpringMaterialName, SetupStretchRodMaterialName, SolveStretchRodMaterialName, ProjectStretchRodMaterialName, SetupBendRodMaterialName, SolveBendRodMaterialName, ProjectBendRodMaterialName, SolveHardCollisionConstraintName, ProjectHardCollisionConstraintName, SolveSoftCollisionConstraintName, ProjectSoftCollisionConstraintName, SetupSoftCollisionConstraintName, ComputeEdgeDirectionName, UpdateMaterialFrameName, ComputeMaterialFrameName, ComputeAirDragForceName, InitGridSamplesName, GetSampleStateName, NeedSimulationResetName, HasGlobalInterpolationName, NeedRestUpdateName, };
3500 Возвращает ValidGpuFunctions.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-652092"></a>

## UNiagaraDataInterfaceHairStrands::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3503 · function

```
void UNiagaraDataInterfaceHairStrands::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 3503–3509

```
3505 Перебор — for (const TCHAR* CommonFile : NDIHairStrandsLocal::CommonShaderFiles)
3507   Вызывает OutHLSL.Appendf(TEXT("#include \"%s\"\n"), CommonFile)
```

<a id="sym-652093"></a>

## UNiagaraDataInterfaceHairStrands::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3511 · function

```
bool UNiagaraDataInterfaceHairStrands::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 3511–3523

```
3513 Если (!Super::AppendCompileHash(InVisitor))
3514   Возвращает false
3516 Перебор — for (const TCHAR* CommonFile : NDIHairStrandsLocal::CommonShaderFiles)
3518   Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfaceHairStrandsHLSLSource"), GetShaderFileHash(CommonFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
3520 Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfaceHairStrandsTemplateHLSLSource"), GetShaderFileHash(NDIHairStrandsLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
3522 Возвращает true
```

<a id="sym-652094"></a>

## UNiagaraDataInterfaceHairStrands::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3525 · function

```
void UNiagaraDataInterfaceHairStrands::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 3525–3537

```
3527 Вызывает Super::GetParameterDefinitionHLSL(ParamInfo, OutHLSL)
3529 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
3534 Объявляет — FString TemplateFile;
3535 Вызывает LoadShaderSourceFile(NDIHairStrandsLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
3536 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-652095"></a>

## UNiagaraDataInterfaceHairStrands::BuildShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3540 · function

```
void UNiagaraDataInterfaceHairStrands::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 3540–3543

```
3542 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIHairStrandsLocal::FShaderParameters>()
```

<a id="sym-652096"></a>

## UNiagaraDataInterfaceHairStrands::SetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3545 · function

```
void UNiagaraDataInterfaceHairStrands::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 3545–3696

```
3547 Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
3548 Объявляет — FNDIHairStrandsProxy& DIProxy = Context.GetProxy<FNDIHairStrandsProxy>();
3549 Объявляет — FNDIHairStrandsData* ProxyData = DIProxy.SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
3551 Объявляет — const TRefCountPtr<FHairGroupInstance> HairGroupInstance = GetRefCountedHairGroupInstance(ProxyData);
3553 Объявляет — FHairGroupInstanceRDG InstanceRDG = Convert(GraphBuilder, HairGroupInstance);
3555 Объявляет — const int32 MeshLODIndex = InstanceRDG.MeshLODIndex;
3556 Объявляет — const bool bIsHairValid = ProxyData != nullptr && ProxyData->HairStrandsBuffer && ProxyData->HairStrandsBuffer->IsInitialized();
3557 Объявляет — const bool bIsRestValid = bIsHairValid && InstanceRDG.IsValid() && // TEMP: These check are only temporary for avoiding crashes while we find the bottom of the issue. ProxyData->HairStrandsBuffer->ParamsScaleBuffer.IsValid() && ProxyData->HairStrandsBuffer->BoundingBoxBuffer.IsValid();
3561 Объявляет — NDIHairStrandsLocal::FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<NDIHairStrandsLocal::FShaderParameters>();
3562 Если (bIsHairValid && bIsRestValid)
3564   Вызывает check(ProxyData)
3566   Объявляет — FNDIHairStrandsBuffer* HairStrandsBuffer = ProxyData->HairStrandsBuffer;
3569   Объявляет — const bool bHasSkinnedInterpolation = InstanceRDG.IsRootValid();
3570   Объявляет — const EHairSimulationInterpolationMode InterpolationModeValue = bHasSkinnedInterpolation ? (ProxyData->GlobalInterpolation ? EHairSimulationInterpolationMode::RBF : EHairSimulationInterpolationMode::Skinned) : EHairSimulationInterpolationMode::Rigid;
3575   Объявляет — const bool bShouldReset = HairStrandsBuffer->bShouldReset || !HairStrandsBuffer->bValidGeometryType;
3576   Записывает в HairStrandsBuffer->ResetCount значение bShouldReset ? 0 : FMath::Min(GHairSimulationMaxDelay + 1, HairStrandsBuffer->ResetCount+ 1)
3578   Объявляет — const int32 NeedResetValue = HairStrandsBuffer->ResetCount <= GHairSimulationMaxDelay;
3579   Объявляет — const int32 RestUpdateValue = GHairSimulationRestUpdate || (NeedResetValue && ProxyData->bSkinningTransfer) ? 1 : 0;
3580   Объявляет — const int32 LocalSimulationValue = ProxyData->LocalSimulation;
3582   Записывает в HairStrandsBuffer->bShouldReset значение false
3583   Записывает в HairStrandsBuffer->bValidGeometryType значение true
3584   Записывает в HairStrandsBuffer->CurrentMeshLOD значение MeshLODIndex
3588   Объявляет — FMatrix44f WorldTransformFloat = FMatrix44f::Identity;
3589   Объявляет — FMatrix44f BoneTransformFloat = FMatrix44f::Identity;
3590   Если (!GEnableProxyInstanceTransform)
3592     Записывает в WorldTransformFloat значение ComputeWorldTransform(ProxyData, HairGroupInstance)
3593     Записывает в BoneTransformFloat значение ComputeBoneTransform(ProxyData, HairGroupInstance)
3595   Иначе
3597     Записывает в WorldTransformFloat значение ComputeWorldTransform(ProxyData, ProxyData->HairGroupInstance)
3598     Записывает в BoneTransformFloat значение ComputeBoneTransform(ProxyData, ProxyData->HairGroupInstance)
3601   Если (ProxyData->BoneLinearVelocity.ContainsNaN() || ProxyData->BoneAngularVelocity.ContainsNaN() || ProxyData->BoneLinearAcceleration.ContainsNaN() || ProxyData->BoneAngularAcceleration.ContainsNaN())
3603     Вызывает UE_LOGF(LogHairStrands, Log, "Bad bones state")
3606   Если (InstanceRDG.IsDeformedValid() && !InstanceRDG.IsRootValid() && InstanceRDG.BindingType == EHairBindingType::Skinning)
3608     Вызывает UE_LOGF(LogHairStrands, Log, "FNDIHairStrandsParametersCS() Groom Asset %ls from component %ls is set to use skinning interpolation but the skin resources are not valid", *HairGroupInstance->Debug.GroomAssetName, *HairGroupInstance->Debug.MeshComponentName)
3613   Записывает в ShaderParameters->BoundingBoxOffsets значение HairStrandsBuffer->BoundingBoxOffsets
3614   Записывает в ShaderParameters->WorldTransform значение WorldTransformFloat
3615   Записывает в ShaderParameters->WorldInverse значение WorldTransformFloat.Inverse()
3616   Записывает в ShaderParameters->WorldRotation значение WorldTransformFloat.GetMatrixWithoutScale().ToQuat()
3617   Записывает в ShaderParameters->NumStrands значение ProxyData->NumStrands
3618   Записывает в ShaderParameters->StrandSize значение ProxyData->StrandsSize
3619   Записывает в ShaderParameters->BoneTransform значение BoneTransformFloat
3620   Записывает в ShaderParameters->BoneInverse значение BoneTransformFloat.Inverse()
3621   Записывает в ShaderParameters->BoneRotation значение BoneTransformFloat.GetMatrixWithoutScale().ToQuat()
3622   Записывает в ShaderParameters->BoneLinearVelocity значение ProxyData->BoneLinearVelocity
3623   Записывает в ShaderParameters->BoneAngularVelocity значение ProxyData->BoneAngularVelocity
3624   Записывает в ShaderParameters->BoneLinearAcceleration значение ProxyData->BoneLinearAcceleration
3625   Записывает в ShaderParameters->BoneAngularAcceleration значение ProxyData->BoneAngularAcceleration
3626   Записывает в ShaderParameters->ResetSimulation значение NeedResetValue
3627   Записывает в ShaderParameters->InterpolationMode значение int32(InterpolationModeValue)
3628   Записывает в ShaderParameters->RestUpdate значение RestUpdateValue
3629   Записывает в ShaderParameters->LocalSimulation значение LocalSimulationValue
3630   Записывает в ShaderParameters->RestRootOffset значение FVector3f::ZeroVector
3631   Записывает в ShaderParameters->DeformedRootOffset значение FVector3f::ZeroVector
3632   Записывает в ShaderParameters->RestPositionOffset значение InstanceRDG.RestPositionOffsetValue
3633   Записывает в ShaderParameters->SampleCount значение InstanceRDG.SampleCount
3634   Записывает в ShaderParameters->RBFLocalSpace значение UE::Groom::IsRBFLocalSpaceEnabled()
3636   Записывает в ShaderParameters->DeformedPositionBuffer значение InstanceRDG.DeformedPositionBufferUAV
3637   Записывает в ShaderParameters->CurvesOffsetsBuffer значение InstanceRDG.CurvesOffsetsBuffer
3638   Записывает в ShaderParameters->RestPositionBuffer значение InstanceRDG.RestPositionBuffer
3639   Записывает в ShaderParameters->DeformedPositionOffset значение InstanceRDG.DeformedPositionOffsetSRV
3640   Записывает в ShaderParameters->RestTrianglePositionBuffer значение InstanceRDG.RestTrianglePositionBuffer
3641   Записывает в ShaderParameters->DeformedTrianglePositionBuffer значение InstanceRDG.DeformedTrianglePositionBuffer
3642   Записывает в ShaderParameters->RestSamplePositionsBuffer значение InstanceRDG.RestSamplePositionsBuffer
3643   Записывает в ShaderParameters->MeshSampleWeightsBuffer значение InstanceRDG.MeshSampleWeightsBuffer
3644   Записывает в ShaderParameters->DeformedSamplePositionsBuffer значение InstanceRDG.DeformedSamplePositionsBuffer
3645   Записывает в ShaderParameters->RootBarycentricCoordinatesBuffer значение InstanceRDG.RootBarycentricCoordinatesBuffer
3646   Записывает в ShaderParameters->RootToUniqueTriangleIndexBuffer значение InstanceRDG.RootToUniqueTriangleIndexBuffer
3648   Записывает в ShaderParameters->BoundingBoxBuffer значение HairStrandsBuffer->BoundingBoxBuffer.GetOrCreateUAV(GraphBuilder)
3649   Записывает в ShaderParameters->ParamsScaleBuffer значение HairStrandsBuffer->ParamsScaleBuffer.GetOrCreateSRV(GraphBuilder)
3651 Иначе
3653   Если (bIsHairValid)
3655     Записывает в ProxyData->HairStrandsBuffer->bValidGeometryType значение false
3658   Записывает в ShaderParameters->BoundingBoxOffsets значение FIntVector4(0, 1, 2, 3)
3659   Записывает в ShaderParameters->WorldTransform значение FMatrix44f::Identity
3660   Записывает в ShaderParameters->WorldInverse значение FMatrix44f::Identity
3661   Записывает в ShaderParameters->WorldRotation значение FQuat4f::Identity
3662   Записывает в ShaderParameters->NumStrands значение 1
3663   Записывает в ShaderParameters->StrandSize значение 1
3664   Записывает в ShaderParameters->BoneTransform значение FMatrix44f::Identity
3665   Записывает в ShaderParameters->BoneInverse значение FMatrix44f::Identity
3666   Записывает в ShaderParameters->BoneRotation значение FQuat4f::Identity
3667   Записывает в ShaderParameters->BoneLinearVelocity значение FVector3f::ZeroVector
3668   Записывает в ShaderParameters->BoneAngularVelocity значение FVector3f::ZeroVector
3669   Записывает в ShaderParameters->BoneLinearAcceleration значение FVector3f::ZeroVector
3670   Записывает в ShaderParameters->BoneAngularAcceleration значение FVector3f::ZeroVector
3671   Записывает в ShaderParameters->ResetSimulation значение 0
3672   Записывает в ShaderParameters->InterpolationMode значение 0
3673   Записывает в ShaderParameters->RestUpdate значение 0
3674   Записывает в ShaderParameters->LocalSimulation значение 0
3675   Записывает в ShaderParameters->RestRootOffset значение FVector3f::ZeroVector
3676   Записывает в ShaderParameters->DeformedRootOffset значение FVector3f::ZeroVector
3677   Записывает в ShaderParameters->RestPositionOffset значение FVector3f::ZeroVector
3678   Записывает в ShaderParameters->SampleCount значение 0
3679   Записывает в ShaderParameters->RBFLocalSpace значение 0
3681   Записывает в ShaderParameters->DeformedPositionBuffer значение InstanceRDG.DeformedPositionBufferUAV
3682   Записывает в ShaderParameters->CurvesOffsetsBuffer значение InstanceRDG.CurvesOffsetsBuffer
3683   Записывает в ShaderParameters->RestPositionBuffer значение InstanceRDG.RestPositionBuffer
3684   Записывает в ShaderParameters->DeformedPositionOffset значение InstanceRDG.DeformedPositionOffsetSRV
3685   Записывает в ShaderParameters->RestTrianglePositionBuffer значение InstanceRDG.RestTrianglePositionBuffer
3686   Записывает в ShaderParameters->DeformedTrianglePositionBuffer значение InstanceRDG.DeformedTrianglePositionBuffer
3687   Записывает в ShaderParameters->RestSamplePositionsBuffer значение InstanceRDG.RestSamplePositionsBuffer
3688   Записывает в ShaderParameters->MeshSampleWeightsBuffer значение InstanceRDG.MeshSampleWeightsBuffer
3689   Записывает в ShaderParameters->DeformedSamplePositionsBuffer значение InstanceRDG.DeformedSamplePositionsBuffer
3690   Записывает в ShaderParameters->RootBarycentricCoordinatesBuffer значение InstanceRDG.RootBarycentricCoordinatesBuffer
3691   Записывает в ShaderParameters->RootToUniqueTriangleIndexBuffer значение InstanceRDG.RootToUniqueTriangleIndexBuffer
3693   Записывает в ShaderParameters->BoundingBoxBuffer значение Context.GetComputeDispatchInterface().GetEmptyBufferUAV(GraphBuilder, PF_R32_UINT)
3694   Записывает в ShaderParameters->ParamsScaleBuffer значение Context.GetComputeDispatchInterface().GetEmptyBufferSRV(GraphBuilder, PF_R32_FLOAT)
```

<a id="sym-652097"></a>

## UNiagaraDataInterfaceHairStrands::ProvidePerInstanceDataForRenderThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3698 · function

```
void UNiagaraDataInterfaceHairStrands::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 3698–3709

```
3700 Вызывает check(Proxy)
3702 Объявляет — FNDIHairStrandsData* GameThreadData = static_cast<FNDIHairStrandsData*>(PerInstanceData);
3703 Объявляет — FNDIHairStrandsData* RenderThreadData = static_cast<FNDIHairStrandsData*>(DataForRenderThread);
3705 Если (GameThreadData && RenderThreadData)
3707   Вызывает RenderThreadData->CopyDatas(GameThreadData)
```

<a id="sym-652098"></a>

## FNDIHairStrandsProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3711 · function

```
void FNDIHairStrandsProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 3711–3730

```
3713 Если (Context.GetSimStageData().bFirstStage)
3715   Объявляет — FNDIHairStrandsData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
3717   Если (ProxyData != nullptr && ProxyData->HairStrandsBuffer != nullptr)
3719     Объявляет — FIntVector4& BoundingBoxOffsets = ProxyData->HairStrandsBuffer->BoundingBoxOffsets;
3720     Объявляет — const int32 FirstOffset = BoundingBoxOffsets[0];
3722     Записывает в BoundingBoxOffsets[0] значение BoundingBoxOffsets[1]
3723     Записывает в BoundingBoxOffsets[1] значение BoundingBoxOffsets[2]
3724     Записывает в BoundingBoxOffsets[2] значение BoundingBoxOffsets[3]
3725     Записывает в BoundingBoxOffsets[3] значение FirstOffset
3727     Вызывает ProxyData->HairStrandsBuffer->Transfer(Context.GetGraphBuilder(), ProxyData->ParamsScale)
```

<a id="sym-652099"></a>

## FNDIHairStrandsProxy::PostSimulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceHairStrands.cpp, строка 3732 · function

```
void FNDIHairStrandsProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 3732–3763

```
3735 Объявляет — FNDIHairStrandsData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
3736 Объявляет — FNDIHairStrandsBuffer* HairStrandsBuffer = ProxyData ? ProxyData->HairStrandsBuffer : nullptr;
3737 Если (!HairStrandsBuffer || !HairStrandsBuffer->IsInitialized())
3739   Завершает вызов без значения
3742 Объявляет — const TRefCountPtr<FHairGroupInstance> HairGroupInstance = GetRefCountedHairGroupInstance(ProxyData);
3745 Объявляет — FHairStrandsDeformedResource* GuideDeformedBuffer = HairGroupInstance.IsValid() ? HairGroupInstance->Guides.DeformedResource : nullptr;
3746 Если (GuideDeformedBuffer && GuideDeformedBuffer->IsInitialized())
3748   Объявляет — const FRDGExternalBuffer& DeformedBuffer = GuideDeformedBuffer->GetBuffer(FHairStrandsDeformedResource::EFrameType::Current);
3749   Если (DeformedBuffer.Buffer.IsValid())
3751     Если (FRHIBuffer* DeformedPositionBuffer = DeformedBuffer.Buffer->GetRHI())
3753       Вызывает Context.GetComputeDispatchInterface().MultiGPUResourceModified(Context.GetGraphBuilder(), DeformedPositionBuffer, false, true)
3758 Если (Context.IsFinalPostSimulate())
3760   Вызывает HairStrandsBuffer->BoundingBoxBuffer.EndGraphUsage()
3761   Вызывает HairStrandsBuffer->ParamsScaleBuffer.EndGraphUsage()
```

<a id="sym-652100"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPressureGrid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-652101"></a>

## UNiagaraDataInterfacePressureGrid::UNiagaraDataInterfacePressureGrid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 47 · function

```
UNiagaraDataInterfacePressureGrid::UNiagaraDataInterfacePressureGrid(FObjectInitializer const & ObjectInitializer)
```

AST · строки 47–52

```
48 Инициализирует — : Super(ObjectInitializer)
50 Вызывает Proxy.Reset(new FNDIPressureGridProxy())
51 Записывает в NumAttributes значение 18
```

<a id="sym-652102"></a>

## UNiagaraDataInterfacePressureGrid::GetFunctionsInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 55 · function

```
void UNiagaraDataInterfacePressureGrid::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 55–200

```
57 Объявляет — using namespace NDIPressureGridLocal;
59 Вызывает Super::GetFunctionsInternal(OutFunctions)
61 Объявляет — FNiagaraFunctionSignature Sig;
62 Записывает в Sig.Name значение GetNodePositionName
63 Записывает в Sig.bMemberFunction значение true
64 Записывает в Sig.bRequiresContext значение false
65 Записывает в Sig.bSupportsGPU значение true
66 Записывает в Sig.bSupportsCPU значение false
67 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
68 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Grid Cell")))
69 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
70 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
71 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Position")))
73 Вызывает OutFunctions.Add(Sig)
76 Объявляет — FNiagaraFunctionSignature Sig;
77 Записывает в Sig.Name значение GetDensityFieldName
78 Записывает в Sig.bMemberFunction значение true
79 Записывает в Sig.bRequiresContext значение false
80 Записывает в Sig.bSupportsGPU значение true
81 Записывает в Sig.bSupportsCPU значение false
82 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
83 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
84 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
85 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Position")))
86 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particle Density")))
88 Вызывает OutFunctions.Add(Sig)
91 Объявляет — FNiagaraFunctionSignature Sig;
92 Записывает в Sig.Name значение UpdateDeformationGradientName
93 Записывает в Sig.bMemberFunction значение true
94 Записывает в Sig.bRequiresContext значение false
95 Записывает в Sig.bSupportsGPU значение true
96 Записывает в Sig.bSupportsCPU значение false
97 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
98 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Delta Time")))
99 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Velocity Gradient")))
100 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Deformation Gradient")))
101 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Deformation Gradient")))
102 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Gradient Determinant")))
104 Вызывает OutFunctions.Add(Sig)
107 Объявляет — FNiagaraFunctionSignature Sig;
108 Записывает в Sig.Name значение BuildDistanceFieldName
109 Записывает в Sig.bMemberFunction значение true
110 Записывает в Sig.bRequiresContext значение false
111 Записывает в Sig.bWriteFunction значение true
112 Записывает в Sig.bSupportsGPU значение true
113 Записывает в Sig.bSupportsCPU значение false
114 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
115 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
116 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
117 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Position")))
118 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Function Status")))
120 Вызывает OutFunctions.Add(Sig)
123 Объявляет — FNiagaraFunctionSignature Sig;
124 Записывает в Sig.Name значение BuildDensityFieldName
125 Записывает в Sig.bMemberFunction значение true
126 Записывает в Sig.bRequiresContext значение false
127 Записывает в Sig.bWriteFunction значение true
128 Записывает в Sig.bSupportsGPU значение true
129 Записывает в Sig.bSupportsCPU значение false
130 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
131 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
132 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
133 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Position")))
134 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particle Mass")))
135 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particle Density")))
136 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Function Status")))
138 Вызывает OutFunctions.Add(Sig)
141 Объявляет — FNiagaraFunctionSignature Sig;
142 Записывает в Sig.Name значение SolveGridPressureName
143 Записывает в Sig.bMemberFunction значение true
144 Записывает в Sig.bRequiresContext значение false
145 Записывает в Sig.bWriteFunction значение true
146 Записывает в Sig.bSupportsGPU значение true
147 Записывает в Sig.bSupportsCPU значение false
148 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
149 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Grid Cell")))
150 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Init Stage")))
151 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Project Status")))
152 Вызывает OutFunctions.Add(Sig)
155 Объявляет — FNiagaraFunctionSignature Sig;
156 Записывает в Sig.Name значение SetSolidBoundaryName
157 Записывает в Sig.bMemberFunction значение true
158 Записывает в Sig.bRequiresContext значение false
159 Записывает в Sig.bWriteFunction значение true
160 Записывает в Sig.bSupportsGPU значение true
161 Записывает в Sig.bSupportsCPU значение false
162 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
163 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Grid Cell")))
164 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Cell Distance")))
165 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Cell Velocity")))
166 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Boundary Status")))
168 Вызывает OutFunctions.Add(Sig)
171 Объявляет — FNiagaraFunctionSignature Sig;
172 Записывает в Sig.Name значение ComputeBoundaryWeightsName
173 Записывает в Sig.bMemberFunction значение true
174 Записывает в Sig.bRequiresContext значение false
175 Записывает в Sig.bWriteFunction значение true
176 Записывает в Sig.bSupportsGPU значение true
177 Записывает в Sig.bSupportsCPU значение false
178 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
179 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Grid Cell")))
180 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Weights Status")))
182 Вызывает OutFunctions.Add(Sig)
185 Объявляет — FNiagaraFunctionSignature Sig;
186 Записывает в Sig.Name значение ScaleCellFieldsName
187 Записывает в Sig.bMemberFunction значение true
188 Записывает в Sig.bRequiresContext значение false
189 Записывает в Sig.bWriteFunction значение true
190 Записывает в Sig.bSupportsGPU значение true
191 Записывает в Sig.bSupportsCPU значение false
192 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("Pressure Grid")))
193 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Grid Cell")))
194 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
195 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Delta Time")))
196 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Transfer Status")))
198 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-652103"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 203 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,BuildDistanceField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652104"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 204 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,BuildDensityField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652105"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 205 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,SolveGridPressure)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652106"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 206 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,SetSolidBoundary)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652107"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 207 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,ScaleCellFields)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652108"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 208 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,ComputeBoundaryWeights)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652109"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 209 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,GetNodePosition)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652110"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 210 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,GetDensityField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652111"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 211 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfacePressureGrid,UpdateDeformationGradient)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652112"></a>

## UNiagaraDataInterfacePressureGrid::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 213 · function

```
void UNiagaraDataInterfacePressureGrid::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 213–264

```
215 Объявляет — using namespace NDIPressureGridLocal;
217 Вызывает Super::GetVMExternalFunction(BindingInfo, InstanceData, OutFunc)
219 Если (BindingInfo.Name == BuildDistanceFieldName)
221   Вызывает check(BindingInfo.GetNumInputs() == 8 && BindingInfo.GetNumOutputs() == 1)
222   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, BuildDistanceField)::Bind(this, OutFunc)
222   Операция — ;
224 Иначе
224   Если (BindingInfo.Name == BuildDensityFieldName)
226     Вызывает check(BindingInfo.GetNumInputs() == 10 && BindingInfo.GetNumOutputs() == 1)
227     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, BuildDensityField)::Bind(this, OutFunc)
227     Операция — ;
229   Иначе
229     Если (BindingInfo.Name == UpdateDeformationGradientName)
231       Вызывает check(BindingInfo.GetNumInputs() == 34 && BindingInfo.GetNumOutputs() == 17)
232       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, UpdateDeformationGradient)::Bind(this, OutFunc)
232       Операция — ;
234     Иначе
234       Если (BindingInfo.Name == GetNodePositionName)
236         Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 3)
237         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, GetNodePosition)::Bind(this, OutFunc)
237         Операция — ;
239       Иначе
239         Если (BindingInfo.Name == GetDensityFieldName)
241           Вызывает check(BindingInfo.GetNumInputs() == 8 && BindingInfo.GetNumOutputs() == 1)
242           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, GetDensityField)::Bind(this, OutFunc)
242           Операция — ;
244         Иначе
244           Если (BindingInfo.Name == SolveGridPressureName)
246             Вызывает check(BindingInfo.GetNumInputs() == 3 && BindingInfo.GetNumOutputs() == 1)
247             Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, SolveGridPressure)::Bind(this, OutFunc)
247             Операция — ;
249           Иначе
249             Если (BindingInfo.Name == SetSolidBoundaryName)
251               Вызывает check(BindingInfo.GetNumInputs() == 6 && BindingInfo.GetNumOutputs() == 1)
252               Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, SetSolidBoundary)::Bind(this, OutFunc)
252               Операция — ;
254             Иначе
254               Если (BindingInfo.Name == ComputeBoundaryWeightsName)
256                 Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
257                 Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, ComputeBoundaryWeights)::Bind(this, OutFunc)
257                 Операция — ;
259               Иначе
259                 Если (BindingInfo.Name == ScaleCellFieldsName)
261                   Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
262                   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfacePressureGrid, ScaleCellFields)::Bind(this, OutFunc)
262                   Операция — ;
```

<a id="sym-652113"></a>

## UNiagaraDataInterfacePressureGrid::BuildDistanceField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 266 · function

```
void UNiagaraDataInterfacePressureGrid::BuildDistanceField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 266–269

```
267 Пустое тело функции.
```

<a id="sym-652114"></a>

## UNiagaraDataInterfacePressureGrid::BuildDensityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 271 · function

```
void UNiagaraDataInterfacePressureGrid::BuildDensityField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 271–274

```
272 Пустое тело функции.
```

<a id="sym-652115"></a>

## UNiagaraDataInterfacePressureGrid::SolveGridPressure

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 276 · function

```
void UNiagaraDataInterfacePressureGrid::SolveGridPressure(FVectorVMExternalFunctionContext & Context)
```

AST · строки 276–279

```
277 Пустое тело функции.
```

<a id="sym-652116"></a>

## UNiagaraDataInterfacePressureGrid::ComputeBoundaryWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 281 · function

```
void UNiagaraDataInterfacePressureGrid::ComputeBoundaryWeights(FVectorVMExternalFunctionContext & Context)
```

AST · строки 281–284

```
282 Пустое тело функции.
```

<a id="sym-652117"></a>

## UNiagaraDataInterfacePressureGrid::SetSolidBoundary

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 286 · function

```
void UNiagaraDataInterfacePressureGrid::SetSolidBoundary(FVectorVMExternalFunctionContext & Context)
```

AST · строки 286–289

```
287 Пустое тело функции.
```

<a id="sym-652118"></a>

## UNiagaraDataInterfacePressureGrid::ScaleCellFields

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 291 · function

```
void UNiagaraDataInterfacePressureGrid::ScaleCellFields(FVectorVMExternalFunctionContext & Context)
```

AST · строки 291–294

```
292 Пустое тело функции.
```

<a id="sym-652119"></a>

## UNiagaraDataInterfacePressureGrid::GetNodePosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 296 · function

```
void UNiagaraDataInterfacePressureGrid::GetNodePosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 296–299

```
297 Пустое тело функции.
```

<a id="sym-652120"></a>

## UNiagaraDataInterfacePressureGrid::GetDensityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 301 · function

```
void UNiagaraDataInterfacePressureGrid::GetDensityField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 301–304

```
302 Пустое тело функции.
```

<a id="sym-652121"></a>

## UNiagaraDataInterfacePressureGrid::UpdateDeformationGradient

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 305 · function

```
void UNiagaraDataInterfacePressureGrid::UpdateDeformationGradient(FVectorVMExternalFunctionContext & Context)
```

AST · строки 305–308

```
306 Пустое тело функции.
```

<a id="sym-652122"></a>

## UNiagaraDataInterfacePressureGrid::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 311 · function

```
bool UNiagaraDataInterfacePressureGrid::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 311–334

```
313 Объявляет — using namespace NDIPressureGridLocal;
315 Если (Super::GetFunctionHLSL(ParamInfo, FunctionInfo, FunctionInstanceIndex, OutHLSL))
317   Возвращает true
320 Объявляет — static const TSet<FName> ValidGpuFunctions = { BuildDistanceFieldName, BuildDensityFieldName, UpdateDeformationGradientName, SolveGridPressureName, GetNodePositionName, GetDensityFieldName, SetSolidBoundaryName, ComputeBoundaryWeightsName, ScaleCellFieldsName, };
333 Возвращает ValidGpuFunctions.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-652123"></a>

## UNiagaraDataInterfacePressureGrid::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 336 · function

```
void UNiagaraDataInterfacePressureGrid::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 336–340

```
338 Вызывает Super::GetCommonHLSL(OutHLSL)
339 Вызывает OutHLSL.Appendf(TEXT("#include \"%s\"\n"), NDIPressureGridLocal::CommonShaderFile)
```

<a id="sym-652124"></a>

## UNiagaraDataInterfacePressureGrid::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 342 · function

```
bool UNiagaraDataInterfacePressureGrid::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 342–351

```
344 Если (!Super::AppendCompileHash(InVisitor))
345   Возвращает false
347 Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfacePressureGridHLSLSource"), GetShaderFileHash(NDIPressureGridLocal::CommonShaderFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
348 Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfacePressureGridTemplateHLSLSource"), GetShaderFileHash(NDIPressureGridLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
350 Возвращает true
```

<a id="sym-652125"></a>

## UNiagaraDataInterfacePressureGrid::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 353 · function

```
void UNiagaraDataInterfacePressureGrid::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 353–365

```
355 Вызывает Super::GetParameterDefinitionHLSL(ParamInfo, OutHLSL)
357 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
362 Объявляет — FString TemplateFile;
363 Вызывает LoadShaderSourceFile(NDIPressureGridLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
364 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-652126"></a>

## FClearPressureGridCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 375 · prototype

```
FClearPressureGridCS FClearPressureGridCS::SHADER_USE_PARAMETER_STRUCT(FClearPressureGridCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-652127"></a>

## FClearPressureGridCS::ModifyCompilationEnvironment

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 377 · function

```
void FClearPressureGridCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 377–381

```
379 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
380 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_HAIR_STRANDS_THREAD_COUNT_PRESSURE)
```

<a id="sym-652128"></a>

## ClearBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 395 · function

```
void ClearBuffer(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FNDIVelocityGridBuffer * CurrentGridBuffer,FNDIVelocityGridBuffer * DestinationGridBuffer,const FIntVector & GridSize,const bool CopyPressure)
```

AST · строки 395–426

```
397 Если (CurrentGridBuffer->GridDataBuffer.IsValid() == false || DestinationGridBuffer->GridDataBuffer.IsValid() == false)
399   Завершает вызов без значения
402 Объявляет — const FIntVector ExtendedSize = GridSize + FIntVector(1, 1, 1);
403 Объявляет — const uint32 ThreadGroupSize = NIAGARA_HAIR_STRANDS_THREAD_COUNT_PRESSURE;
404 Объявляет — const FIntVector ThreadGroupCount( FMath::DivideAndRoundUp((uint32)ExtendedSize.X, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)ExtendedSize.Y, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)ExtendedSize.Z, ThreadGroupSize) );
410 Объявляет — TShaderMapRef<FClearPressureGridCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
412 Объявляет — FClearPressureGridCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FClearPressureGridCS::FParameters>();
413 Записывает в PassParameters->GridSize значение ExtendedSize
414 Записывает в PassParameters->CopyPressure значение CopyPressure
415 Записывает в PassParameters->GridCurrentBuffer значение CurrentGridBuffer->GridDataBuffer.GetOrCreateSRV(GraphBuilder)
416 Записывает в PassParameters->GridDestinationBuffer значение DestinationGridBuffer->GridDataBuffer.GetOrCreateUAV(GraphBuilder)
418 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VelocityGrid::ClearTexture"), ERDGPassFlags::Compute, ComputeShader, PassParameters, ThreadGroupCount )
```

<a id="sym-652129"></a>

## FNDIPressureGridProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfacePressureGrid.cpp, строка 430 · function

```
void FNDIPressureGridProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 430–441

```
432 Объявляет — FNDIVelocityGridData* ProxyData = FNDIVelocityGridProxy::SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
434 Если (ProxyData != nullptr)
436   Если (Context.GetSimStageData().bFirstStage)
438     Вызывает ClearBuffer(Context.GetGraphBuilder(), Context.GetComputeDispatchInterface().GetFeatureLevel(), ProxyData->CurrentGridBuffer, ProxyData->DestinationGridBuffer, ProxyData->GridSize, true)
```

<a id="sym-652130"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVelocityGrid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-652131"></a>

## NDIVelocityGridLocal::SHADER_PARAMETER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 32 · prototype

```
FShaderParameters, NDIVelocityGridLocal::SHADER_PARAMETER(FMatrix44f,WorldTransform)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-652132"></a>

## FNDIVelocityGridBuffer::Initialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 52 · function

```
void FNDIVelocityGridBuffer::Initialize(const FIntVector InGridSize,const int32 InNumAttributes)
```

AST · строки 52–56

```
54 Записывает в GridSize значение InGridSize
55 Записывает в NumAttributes значение InNumAttributes
```

<a id="sym-652133"></a>

## FNDIVelocityGridBuffer::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 58 · function

```
void FNDIVelocityGridBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 58–70

```
60 Если (GridSize.X != 0 && GridSize.Y != 0 && GridSize.Z != 0)
62   Объявляет — static const uint32 NumComponents = NumAttributes;
64   Объявляет — FMemMark MemMark(FMemStack::Get());
65   Объявляет — FRDGBuilder GraphBuilder(RHICmdList.GetAsImmediate());
66   Вызывает GridDataBuffer.Initialize(GraphBuilder, TEXT("FNDIVelocityGridBuffer"), EPixelFormat::PF_R32_SINT, sizeof(int32), (GridSize.X + 1) * NumComponents * (GridSize.Y + 1) * (GridSize.Z + 1))
67   Вызывает GridDataBuffer.EndGraphUsage()
68   Вызывает GraphBuilder.Execute()
```

<a id="sym-652134"></a>

## FNDIVelocityGridBuffer::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 72 · function

```
void FNDIVelocityGridBuffer::ReleaseRHI()
```

Передаёт управление GridDataBuffer.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает GridDataBuffer.Release()
```

<a id="sym-652135"></a>

## FNDIVelocityGridData::Swap

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 79 · function

```
void FNDIVelocityGridData::Swap()
```

AST · строки 79–84

```
81 Объявляет — FNDIVelocityGridBuffer* StoredBufferPointer = CurrentGridBuffer;
82 Записывает в CurrentGridBuffer значение DestinationGridBuffer
83 Записывает в DestinationGridBuffer значение StoredBufferPointer
```

<a id="sym-652136"></a>

## FNDIVelocityGridData::Release

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 86 · function

```
void FNDIVelocityGridData::Release()
```

AST · строки 86–109

```
88 Если (CurrentGridBuffer)
90   Вызывает ENQUEUE_RENDER_COMMAND(DeleteResourceA)( [ParamPointerToRelease = CurrentGridBuffer](FRHICommandListImmediate& RHICmdList) { ParamPointerToRelease->ReleaseResource(); delete ParamPointerToRelease; })
96   Записывает в CurrentGridBuffer значение nullptr
98 Если (DestinationGridBuffer)
101   Вызывает ENQUEUE_RENDER_COMMAND(DeleteResourceB)( [ParamPointerToRelease = DestinationGridBuffer](FRHICommandListImmediate& RHICmdList) { ParamPointerToRelease->ReleaseResource(); delete ParamPointerToRelease; })
107   Записывает в DestinationGridBuffer значение nullptr
```

<a id="sym-652137"></a>

## FNDIVelocityGridData::Release::__anon7adf7e660102

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 92 · function

```
FNDIVelocityGridData::Release::__anon7adf7e660102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [ParamPointerToRelease = CurrentGridBuffer]
93 Вызывает ParamPointerToRelease->ReleaseResource()
94 Операция — delete ParamPointerToRelease
```

<a id="sym-652138"></a>

## FNDIVelocityGridData::Release::__anon7adf7e660202

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 103 · function

```
FNDIVelocityGridData::Release::__anon7adf7e660202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [ParamPointerToRelease = DestinationGridBuffer]
104 Вызывает ParamPointerToRelease->ReleaseResource()
105 Операция — delete ParamPointerToRelease
```

<a id="sym-652139"></a>

## FNDIVelocityGridData::Resize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 111 · function

```
void FNDIVelocityGridData::Resize()
```

AST · строки 111–127

```
113 Если (NeedResize)
115   Если (CurrentGridBuffer)
117     Вызывает CurrentGridBuffer->Initialize(GridSize, NumAttributes)
118     Вызывает BeginInitResource(CurrentGridBuffer)
120   Если (DestinationGridBuffer)
122     Вызывает DestinationGridBuffer->Initialize(GridSize, NumAttributes)
123     Вызывает BeginInitResource(DestinationGridBuffer)
125   Записывает в NeedResize значение false
```

<a id="sym-652140"></a>

## FNDIVelocityGridData::Init

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 129 · function

```
bool FNDIVelocityGridData::Init(const FIntVector & InGridSize,const int32 InNumAttributes,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 129–150

```
131 Записывает в CurrentGridBuffer значение nullptr
132 Записывает в DestinationGridBuffer значение nullptr
134 Записывает в GridSize значение FIntVector(1, 1, 1)
135 Записывает в NeedResize значение true
136 Записывает в WorldTransform значение WorldInverse = FMatrix::Identity
138 Если (InGridSize[0] != 0 && InGridSize[1] != 0 && InGridSize[2] != 0)
140   Записывает в GridSize значение InGridSize
141   Записывает в NumAttributes значение InNumAttributes
143   Записывает в CurrentGridBuffer значение new FNDIVelocityGridBuffer()
144   Записывает в DestinationGridBuffer значение new FNDIVelocityGridBuffer()
146   Вызывает Resize()
149 Возвращает true
```

<a id="sym-652141"></a>

## UNiagaraDataInterfaceVelocityGrid::UNiagaraDataInterfaceVelocityGrid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 154 · function

```
UNiagaraDataInterfaceVelocityGrid::UNiagaraDataInterfaceVelocityGrid(FObjectInitializer const & ObjectInitializer)
```

AST · строки 154–160

```
155 Инициализирует — : Super(ObjectInitializer) , GridSize(10)
158 Вызывает Proxy.Reset(new FNDIVelocityGridProxy())
159 Записывает в NumAttributes значение 6
```

<a id="sym-652142"></a>

## UNiagaraDataInterfaceVelocityGrid::InitPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 162 · function

```
bool UNiagaraDataInterfaceVelocityGrid::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 162–176

```
164 Объявляет — const FIntVector ClampedSize = FIntVector(FMath::Clamp(GridSize.X, 0, 50), FMath::Clamp(GridSize.Y, 0, 50), FMath::Clamp(GridSize.Z, 0, 50));
166 Если (GridSize != ClampedSize)
168   Вызывает UE_LOGF(LogVelocityGrid, Warning, "The grid size is beyond its maximum value (50)")
170 Записывает в GridSize значение ClampedSize
172 Объявляет — FNDIVelocityGridData* InstanceData = new (PerInstanceData) FNDIVelocityGridData();
173 Вызывает check(InstanceData)
175 Возвращает InstanceData->Init(this->GridSize, NumAttributes, SystemInstance)
```

<a id="sym-652143"></a>

## UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 178 · function

```
void UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 178–192

```
180 Объявляет — FNDIVelocityGridData* InstanceData = static_cast<FNDIVelocityGridData*>(PerInstanceData);
182 Вызывает InstanceData->Release()
183 Вызывает InstanceData->~FNDIVelocityGridData()
185 Объявляет — FNDIVelocityGridProxy* ThisProxy = GetProxyAs<FNDIVelocityGridProxy>();
186 Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraDIDestroyInstanceData) ( [ThisProxy, InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { ThisProxy->SystemInstancesToProxyData.Remove(InstanceID); } )
```

<a id="sym-652144"></a>

## UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData::__anon7adf7e660302

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 188 · function

```
UNiagaraDataInterfaceVelocityGrid::DestroyPerInstanceData::__anon7adf7e660302(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [ThisProxy, InstanceID = SystemInstance->GetId()]
189 Вызывает ThisProxy->SystemInstancesToProxyData.Remove(InstanceID)
```

<a id="sym-652145"></a>

## UNiagaraDataInterfaceVelocityGrid::PerInstanceTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 194 · function

```
bool UNiagaraDataInterfaceVelocityGrid::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float InDeltaSeconds)
```

AST · строки 194–209

```
196 Объявляет — FNDIVelocityGridData* InstanceData = static_cast<FNDIVelocityGridData*>(PerInstanceData);
198 Объявляет — bool RequireReset = false;
199 Если (InstanceData)
201   Записывает в InstanceData->WorldTransform значение SystemInstance->GetWorldTransform().ToMatrixWithScale()
203   Если (InstanceData->NeedResize)
205     Вызывает InstanceData->Resize()
208 Возвращает RequireReset
```

<a id="sym-652146"></a>

## UNiagaraDataInterfaceVelocityGrid::CopyToInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 211 · function

```
bool UNiagaraDataInterfaceVelocityGrid::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 211–222

```
213 Если (!Super::CopyToInternal(Destination))
215   Возвращает false
218 Объявляет — UNiagaraDataInterfaceVelocityGrid* OtherTyped = CastChecked<UNiagaraDataInterfaceVelocityGrid>(Destination);
219 Записывает в OtherTyped->GridSize значение GridSize
221 Возвращает true
```

<a id="sym-652147"></a>

## UNiagaraDataInterfaceVelocityGrid::Equals

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 224 · function

```
bool UNiagaraDataInterfaceVelocityGrid::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 224–233

```
226 Если (!Super::Equals(Other))
228   Возвращает false
230 Объявляет — const UNiagaraDataInterfaceVelocityGrid* OtherTyped = CastChecked<const UNiagaraDataInterfaceVelocityGrid>(Other);
232 Возвращает (OtherTyped->GridSize == GridSize)
```

<a id="sym-652148"></a>

## UNiagaraDataInterfaceVelocityGrid::AppendCompileHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 236 · function

```
bool UNiagaraDataInterfaceVelocityGrid::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 236–248

```
238 Если (!Super::AppendCompileHash(InVisitor))
240   Возвращает false
243 Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfaceVelocityGridHLSLSource"), GetShaderFileHash(NDIVelocityGridLocal::CommonShaderFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
244 Вызывает InVisitor->UpdateString(TEXT("NiagaraDataInterfaceVelocityGridTemplateHLSLSource"), GetShaderFileHash(NDIVelocityGridLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5).ToString())
245 Вызывает InVisitor->UpdateShaderParameters<NDIVelocityGridLocal::FShaderParameters>()
247 Возвращает true
```

<a id="sym-652149"></a>

## UNiagaraDataInterfaceVelocityGrid::PostInitProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 251 · function

```
void UNiagaraDataInterfaceVelocityGrid::PostInitProperties()
```

AST · строки 251–260

```
253 Вызывает Super::PostInitProperties()
255 Если (HasAnyFlags(RF_ClassDefaultObject))
257   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
258   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-652150"></a>

## UNiagaraDataInterfaceVelocityGrid::GetFunctionsInternal

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 263 · function

```
void UNiagaraDataInterfaceVelocityGrid::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 263–347

```
265 Объявляет — using namespace NDIVelocityGridLocal;
268 Объявляет — FNiagaraFunctionSignature Sig;
269 Записывает в Sig.Name значение BuildVelocityFieldName
270 Записывает в Sig.bMemberFunction значение true
271 Записывает в Sig.bRequiresContext значение false
272 Записывает в Sig.bWriteFunction значение true
273 Записывает в Sig.bSupportsGPU значение true
274 Записывает в Sig.bSupportsCPU значение false
275 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT(" Velocity Grid")))
276 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
277 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
278 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Position")))
279 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particle Mass")))
280 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Velocity")))
281 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Velocity Gradient")))
282 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Function Status")))
284 Вызывает OutFunctions.Add(Sig)
287 Объявляет — FNiagaraFunctionSignature Sig;
288 Записывает в Sig.Name значение SampleVelocityFieldName
289 Записывает в Sig.bMemberFunction значение true
290 Записывает в Sig.bRequiresContext значение false
291 Записывает в Sig.bSupportsGPU значение true
292 Записывает в Sig.bSupportsCPU значение false
293 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT(" Velocity Grid")))
294 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
295 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
296 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Position")))
297 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Scaled Velocity")))
298 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particle Mass")))
299 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particle Velocity")))
300 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Velocity Gradient")))
302 Вызывает OutFunctions.Add(Sig)
305 Объявляет — FNiagaraFunctionSignature Sig;
306 Записывает в Sig.Name значение ComputeGridSizeName
307 Записывает в Sig.bMemberFunction значение true
308 Записывает в Sig.bRequiresContext значение false
309 Записывает в Sig.bSupportsGPU значение true
310 Записывает в Sig.bSupportsCPU значение false
311 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT(" Velocity Grid")))
312 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Center")))
313 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Extent")))
314 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Origin")))
315 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Grid Length")))
317 Вызывает OutFunctions.Add(Sig)
320 Объявляет — FNiagaraFunctionSignature Sig;
321 Записывает в Sig.Name значение UpdateGridTransformName
322 Записывает в Sig.bMemberFunction значение true
323 Записывает в Sig.bRequiresContext значение false
324 Записывает в Sig.bWriteFunction значение true
325 Записывает в Sig.bSupportsGPU значение false
326 Записывает в Sig.bSupportsCPU значение true
327 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT(" Velocity Grid")))
328 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Grid Transform")))
329 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Function Status")))
331 Вызывает OutFunctions.Add(Sig)
334 Объявляет — FNiagaraFunctionSignature Sig;
335 Записывает в Sig.Name значение SetGridDimensionName
336 Записывает в Sig.bMemberFunction значение true
337 Записывает в Sig.bRequiresContext значение false
338 Записывает в Sig.bWriteFunction значение true
339 Записывает в Sig.bSupportsGPU значение true
340 Записывает в Sig.bSupportsCPU значение true
341 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT(" Velocity Grid")))
342 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Grid Dimension")))
343 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Function Status")))
345 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-652151"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 350 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid,BuildVelocityField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652152"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 351 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid,SampleVelocityField)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652153"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 352 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid,ComputeGridSize)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652154"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 353 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid,UpdateGridTransform)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652155"></a>

## DEFINE_NDI_DIRECT_FUNC_BINDER

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 354 · prototype

```
DEFINE_NDI_DIRECT_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid,SetGridDimension)
```

[Одноимённые определения макроса](macros.md#macro-428)

<a id="sym-652156"></a>

## UNiagaraDataInterfaceVelocityGrid::GetVMExternalFunction

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 356 · function

```
void UNiagaraDataInterfaceVelocityGrid::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST с фрагментами · строки 356–385

```
358 Объявляет — using namespace NDIVelocityGridLocal;
360 Если (BindingInfo.Name == BuildVelocityFieldName)
362   Вызывает check(BindingInfo.GetNumInputs() == 28 && BindingInfo.GetNumOutputs() == 1)
363   Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid, BuildVelocityField)::Bind(this, OutFunc)
363   Операция — ;
365 Иначе
365   Если (BindingInfo.Name == SampleVelocityFieldName)
367     Вызывает check(BindingInfo.GetNumInputs() == 9 && BindingInfo.GetNumOutputs() == 20)
368     Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid, SampleVelocityField)::Bind(this, OutFunc)
368     Операция — ;
370   Иначе
370     Если (BindingInfo.Name == ComputeGridSizeName)
372       Вызывает check(BindingInfo.GetNumInputs() == 7 && BindingInfo.GetNumOutputs() == 4)
373       Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid, ComputeGridSize)::Bind(this, OutFunc)
373       Операция — ;
375     Иначе
375       Если (BindingInfo.Name == UpdateGridTransformName)
377         Вызывает check(BindingInfo.GetNumInputs() == 17 && BindingInfo.GetNumOutputs() == 1)
378         Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid, UpdateGridTransform)::Bind(this, OutFunc)
378         Операция — ;
380       Иначе
380         Если (BindingInfo.Name == SetGridDimensionName)
382           Вызывает check(BindingInfo.GetNumInputs() == 4 && BindingInfo.GetNumOutputs() == 1)
383           Фрагмент с неоднозначным синтаксисом — NDI_FUNC_BINDER(UNiagaraDataInterfaceVelocityGrid, SetGridDimension)::Bind(this, OutFunc)
383           Операция — ;
```

<a id="sym-652157"></a>

## UNiagaraDataInterfaceVelocityGrid::BuildVelocityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 387 · function

```
void UNiagaraDataInterfaceVelocityGrid::BuildVelocityField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 387–390

```
388 Пустое тело функции.
```

<a id="sym-652158"></a>

## UNiagaraDataInterfaceVelocityGrid::SampleVelocityField

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 392 · function

```
void UNiagaraDataInterfaceVelocityGrid::SampleVelocityField(FVectorVMExternalFunctionContext & Context)
```

AST · строки 392–395

```
393 Пустое тело функции.
```

<a id="sym-652159"></a>

## UNiagaraDataInterfaceVelocityGrid::ComputeGridSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 397 · function

```
void UNiagaraDataInterfaceVelocityGrid::ComputeGridSize(FVectorVMExternalFunctionContext & Context)
```

AST · строки 397–400

```
398 Пустое тело функции.
```

<a id="sym-652160"></a>

## UNiagaraDataInterfaceVelocityGrid::SetGridDimension

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 402 · function

```
void UNiagaraDataInterfaceVelocityGrid::SetGridDimension(FVectorVMExternalFunctionContext & Context)
```

AST · строки 402–423

```
404 Объявляет — VectorVM::FUserPtrHandler<FNDIVelocityGridData> InstData(Context);
405 Объявляет — VectorVM::FExternalFuncInputHandler<float> GridDimensionX(Context);
406 Объявляет — VectorVM::FExternalFuncInputHandler<float> GridDimensionY(Context);
407 Объявляет — VectorVM::FExternalFuncInputHandler<float> GridDimensionZ(Context);
409 Объявляет — VectorVM::FExternalFuncRegisterHandler<bool> OutFunctionStatus(Context);
411 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
413   Объявляет — FIntVector GridDimension;
414   Записывает в GridDimension.X значение *GridDimensionX.GetDestAndAdvance()
415   Записывает в GridDimension.Y значение *GridDimensionY.GetDestAndAdvance()
416   Записывает в GridDimension.Z значение *GridDimensionZ.GetDestAndAdvance()
418   Записывает в InstData->GridSize значение GridDimension
419   Записывает в InstData->NeedResize значение true
421   Записывает в *OutFunctionStatus.GetDestAndAdvance() значение true
```

<a id="sym-652161"></a>

## UNiagaraDataInterfaceVelocityGrid::UpdateGridTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 425 · function

```
void UNiagaraDataInterfaceVelocityGrid::UpdateGridTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 425–479

```
427 Объявляет — VectorVM::FUserPtrHandler<FNDIVelocityGridData> InstData(Context);
429 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out00(Context);
430 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out01(Context);
431 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out02(Context);
432 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out03(Context);
434 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out10(Context);
435 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out11(Context);
436 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out12(Context);
437 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out13(Context);
439 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out20(Context);
440 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out21(Context);
441 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out22(Context);
442 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out23(Context);
444 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out30(Context);
445 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out31(Context);
446 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out32(Context);
447 Объявляет — VectorVM::FExternalFuncInputHandler<float> Out33(Context);
449 Объявляет — VectorVM::FExternalFuncRegisterHandler<bool> OutTransformStatus(Context);
451 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Context.GetNumInstances(); ++InstanceIdx)
453   Объявляет — FMatrix Transform;
454   Записывает в Transform.M[0][0] значение *Out00.GetDestAndAdvance()
455   Записывает в Transform.M[0][1] значение *Out01.GetDestAndAdvance()
456   Записывает в Transform.M[0][2] значение *Out02.GetDestAndAdvance()
457   Записывает в Transform.M[0][3] значение *Out03.GetDestAndAdvance()
459   Записывает в Transform.M[1][0] значение *Out10.GetDestAndAdvance()
460   Записывает в Transform.M[1][1] значение *Out11.GetDestAndAdvance()
461   Записывает в Transform.M[1][2] значение *Out12.GetDestAndAdvance()
462   Записывает в Transform.M[1][3] значение *Out13.GetDestAndAdvance()
464   Записывает в Transform.M[2][0] значение *Out20.GetDestAndAdvance()
465   Записывает в Transform.M[2][1] значение *Out21.GetDestAndAdvance()
466   Записывает в Transform.M[2][2] значение *Out22.GetDestAndAdvance()
467   Записывает в Transform.M[2][3] значение *Out23.GetDestAndAdvance()
469   Записывает в Transform.M[3][0] значение *Out30.GetDestAndAdvance()
470   Записывает в Transform.M[3][1] значение *Out31.GetDestAndAdvance()
471   Записывает в Transform.M[3][2] значение *Out32.GetDestAndAdvance()
472   Записывает в Transform.M[3][3] значение *Out33.GetDestAndAdvance()
474   Записывает в InstData->WorldTransform значение Transform
475   Записывает в InstData->WorldInverse значение Transform.Inverse()
477   Записывает в *OutTransformStatus.GetDestAndAdvance() значение true
```

<a id="sym-652162"></a>

## UNiagaraDataInterfaceVelocityGrid::GetFunctionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 482 · function

```
bool UNiagaraDataInterfaceVelocityGrid::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 482–494

```
484 Объявляет — using namespace NDIVelocityGridLocal;
486 Объявляет — static const TSet<FName> ValidGpuFunctions = { BuildVelocityFieldName, SampleVelocityFieldName, ComputeGridSizeName, };
493 Возвращает ValidGpuFunctions.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-652163"></a>

## UNiagaraDataInterfaceVelocityGrid::GetCommonHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 496 · function

```
void UNiagaraDataInterfaceVelocityGrid::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 496–499

```
498 Вызывает OutHLSL.Appendf(TEXT("#include \"%s\"\n"), NDIVelocityGridLocal::CommonShaderFile)
```

<a id="sym-652164"></a>

## UNiagaraDataInterfaceVelocityGrid::GetParameterDefinitionHLSL

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 501 · function

```
void UNiagaraDataInterfaceVelocityGrid::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 501–513

```
503 Вызывает Super::GetParameterDefinitionHLSL(ParamInfo, OutHLSL)
505 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
510 Объявляет — FString TemplateFile;
511 Вызывает LoadShaderSourceFile(NDIVelocityGridLocal::TemplateShaderFile, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
512 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-652165"></a>

## UNiagaraDataInterfaceVelocityGrid::BuildShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 516 · function

```
void UNiagaraDataInterfaceVelocityGrid::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 516–519

```
518 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIVelocityGridLocal::FShaderParameters>()
```

<a id="sym-652166"></a>

## UNiagaraDataInterfaceVelocityGrid::SetShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 521 · function

```
void UNiagaraDataInterfaceVelocityGrid::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 521–548

```
523 Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
524 Объявляет — FNDIVelocityGridProxy& DIProxy = Context.GetProxy<FNDIVelocityGridProxy>();
525 Объявляет — FNDIVelocityGridData* ProxyData = DIProxy.SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
527 Объявляет — NDIVelocityGridLocal::FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<NDIVelocityGridLocal::FShaderParameters>();
529 Если (ProxyData != nullptr && ProxyData->CurrentGridBuffer != nullptr && ProxyData->DestinationGridBuffer != nullptr && ProxyData->CurrentGridBuffer->IsInitialized() && ProxyData->DestinationGridBuffer->IsInitialized())
532   Записывает в ShaderParameters->GridSize значение ProxyData->GridSize
533   Записывает в ShaderParameters->WorldTransform значение FMatrix44f(ProxyData->WorldTransform)
534   Записывает в ShaderParameters->WorldInverse значение FMatrix44f(ProxyData->WorldInverse)
536   Записывает в ShaderParameters->GridCurrentBuffer значение ProxyData->CurrentGridBuffer->GridDataBuffer.GetOrCreateSRV(GraphBuilder)
537   Записывает в ShaderParameters->GridDestinationBuffer значение ProxyData->DestinationGridBuffer->GridDataBuffer.GetOrCreateUAV(GraphBuilder)
539 Иначе
541   Записывает в ShaderParameters->GridSize значение FIntVector::ZeroValue
542   Записывает в ShaderParameters->WorldTransform значение FMatrix44f::Identity
543   Записывает в ShaderParameters->WorldInverse значение FMatrix44f::Identity
545   Записывает в ShaderParameters->GridCurrentBuffer значение Context.GetComputeDispatchInterface().GetEmptyBufferSRV(GraphBuilder, EPixelFormat::PF_R32_SINT)
546   Записывает в ShaderParameters->GridDestinationBuffer значение Context.GetComputeDispatchInterface().GetEmptyBufferUAV(GraphBuilder, EPixelFormat::PF_R32_SINT)
```

<a id="sym-652167"></a>

## UNiagaraDataInterfaceVelocityGrid::ProvidePerInstanceDataForRenderThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 550 · function

```
void UNiagaraDataInterfaceVelocityGrid::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 550–560

```
552 Объявляет — FNDIVelocityGridData* GameThreadData = static_cast<FNDIVelocityGridData*>(PerInstanceData);
553 Объявляет — FNDIVelocityGridData* RenderThreadData = static_cast<FNDIVelocityGridData*>(DataForRenderThread);
555 Записывает в RenderThreadData->WorldTransform значение GameThreadData->WorldTransform
556 Записывает в RenderThreadData->WorldInverse значение GameThreadData->WorldInverse
557 Записывает в RenderThreadData->CurrentGridBuffer значение GameThreadData->CurrentGridBuffer
558 Записывает в RenderThreadData->DestinationGridBuffer значение GameThreadData->DestinationGridBuffer
559 Записывает в RenderThreadData->GridSize значение GameThreadData->GridSize
```

<a id="sym-652168"></a>

## FNDIVelocityGridProxy::ConsumePerInstanceDataFromGameThread

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 564 · function

```
void FNDIVelocityGridProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 564–583

```
566 Объявляет — FNDIVelocityGridData* SourceData = static_cast<FNDIVelocityGridData*>(PerInstanceData);
567 Объявляет — FNDIVelocityGridData* TargetData = &(SystemInstancesToProxyData.FindOrAdd(Instance));
569 Вызывает ensure(TargetData)
570 Если (TargetData)
572   Записывает в TargetData->WorldTransform значение SourceData->WorldTransform
573   Записывает в TargetData->WorldInverse значение SourceData->WorldInverse
574   Записывает в TargetData->GridSize значение SourceData->GridSize
575   Записывает в TargetData->DestinationGridBuffer значение SourceData->DestinationGridBuffer
576   Записывает в TargetData->CurrentGridBuffer значение SourceData->CurrentGridBuffer
578 Иначе
580   Вызывает UE_LOGF(LogVelocityGrid, Log, "ConsumePerInstanceDataFromGameThread() ... could not find %ls", *FNiagaraUtilities::SystemInstanceIDToString(Instance))
582 Вызывает SourceData->~FNDIVelocityGridData()
```

<a id="sym-652169"></a>

## FClearVelocityGridCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 592 · prototype

```
FClearVelocityGridCS FClearVelocityGridCS::SHADER_USE_PARAMETER_STRUCT(FClearVelocityGridCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-652170"></a>

## FClearVelocityGridCS::ModifyCompilationEnvironment

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 594 · function

```
void FClearVelocityGridCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 594–598

```
596 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
597 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_HAIR_STRANDS_THREAD_COUNT_VELOCITY)
```

<a id="sym-652171"></a>

## ClearTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 608 · function

```
void ClearTexture(FRDGBuilder & GraphBuilder,FNDIVelocityGridBuffer * DestinationGridBuffer,const FIntVector & InGridSize)
```

AST · строки 608–637

```
610 Если (DestinationGridBuffer->GridDataBuffer.IsValid() == false)
612   Завершает вызов без значения
615 Объявляет — const FIntVector GridSize((InGridSize.X + 1) * DestinationGridBuffer->NumAttributes, InGridSize.Y + 1, InGridSize.Z + 1);
616 Объявляет — const uint32 ThreadGroupSize = NIAGARA_HAIR_STRANDS_THREAD_COUNT_VELOCITY;
617 Объявляет — const FIntVector ThreadGroupCount( FMath::DivideAndRoundUp((uint32)GridSize.X, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)GridSize.Y, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)GridSize.Z, ThreadGroupSize) );
623 Объявляет — TShaderMapRef<FClearVelocityGridCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
625 Объявляет — FClearVelocityGridCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FClearVelocityGridCS::FParameters>();
626 Записывает в PassParameters->GridSize значение GridSize
627 Записывает в PassParameters->GridDestinationBuffer значение DestinationGridBuffer->GridDataBuffer.GetOrCreateUAV(GraphBuilder)
629 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VelocityGrid::ClearTexture"), ERDGPassFlags::Compute, ComputeShader, PassParameters, ThreadGroupCount )
```

<a id="sym-652172"></a>

## FCopyVelocityGridCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 644 · prototype

```
FCopyVelocityGridCS FCopyVelocityGridCS::SHADER_USE_PARAMETER_STRUCT(FCopyVelocityGridCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-652173"></a>

## FCopyVelocityGridCS::ModifyCompilationEnvironment

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 646 · function

```
void FCopyVelocityGridCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 646–650

```
648 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
649 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_COUNT"), NIAGARA_HAIR_STRANDS_THREAD_COUNT_VELOCITY)
```

<a id="sym-652174"></a>

## CopyTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 661 · function

```
void CopyTexture(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FNDIVelocityGridBuffer * CurrentGridBuffer,FNDIVelocityGridBuffer * DestinationGridBuffer,const FIntVector & InGridSize)
```

AST · строки 661–691

```
663 Если (DestinationGridBuffer->GridDataBuffer.IsValid() == false || CurrentGridBuffer->GridDataBuffer.IsValid() == false)
665   Завершает вызов без значения
668 Объявляет — TShaderMapRef<FCopyVelocityGridCS> ComputeShader(GetGlobalShaderMap(FeatureLevel));
670 Объявляет — const FIntVector GridSize((InGridSize.X + 1) * DestinationGridBuffer->NumAttributes, InGridSize.Y + 1, InGridSize.Z + 1);
671 Объявляет — const uint32 ThreadGroupSize = NIAGARA_HAIR_STRANDS_THREAD_COUNT_VELOCITY;
672 Объявляет — const FIntVector ThreadGroupCount( FMath::DivideAndRoundUp((uint32)GridSize.X, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)GridSize.Y, ThreadGroupSize), FMath::DivideAndRoundUp((uint32)GridSize.Z, ThreadGroupSize) );
678 Объявляет — FCopyVelocityGridCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyVelocityGridCS::FParameters>();
679 Записывает в PassParameters->GridSize значение GridSize
680 Записывает в PassParameters->GridCurrentBuffer значение CurrentGridBuffer->GridDataBuffer.GetOrCreateSRV(GraphBuilder)
681 Записывает в PassParameters->GridDestinationBuffer значение DestinationGridBuffer->GridDataBuffer.GetOrCreateUAV(GraphBuilder)
683 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VelocityGrid::CopyTexture"), ERDGPassFlags::Compute, ComputeShader, PassParameters, ThreadGroupCount )
```

<a id="sym-652175"></a>

## FNDIVelocityGridProxy::PreStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 693 · function

```
void FNDIVelocityGridProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 693–703

```
695 Объявляет — FNDIVelocityGridData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
696 Если (ProxyData != nullptr)
698   Если (Context.GetSimStageData().bFirstStage)
700     Вызывает ClearTexture(Context.GetGraphBuilder(), ProxyData->DestinationGridBuffer, ProxyData->GridSize)
```

<a id="sym-652176"></a>

## FNDIVelocityGridProxy::PostStage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 705 · function

```
void FNDIVelocityGridProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

AST · строки 705–716

```
707 Объявляет — FNDIVelocityGridData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
708 Если (ProxyData != nullptr)
711   Вызывает CopyTexture(Context.GetGraphBuilder(), Context.GetComputeDispatchInterface().GetFeatureLevel(), ProxyData->DestinationGridBuffer, ProxyData->CurrentGridBuffer, ProxyData->GridSize)
```

<a id="sym-652177"></a>

## FNDIVelocityGridProxy::PostSimulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 718 · function

```
void FNDIVelocityGridProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 718–734

```
720 Если (Context.IsFinalPostSimulate())
722   Если (FNDIVelocityGridData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID()))
724     Если (ProxyData->CurrentGridBuffer->GridDataBuffer.IsValid())
726       Вызывает ProxyData->CurrentGridBuffer->GridDataBuffer.EndGraphUsage()
728     Если (ProxyData->DestinationGridBuffer->GridDataBuffer.IsValid())
730       Вызывает ProxyData->DestinationGridBuffer->GridDataBuffer.EndGraphUsage()
```

<a id="sym-652178"></a>

## FNDIVelocityGridProxy::ResetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 736 · function

```
void FNDIVelocityGridProxy::ResetData(const FNDIGpuComputeResetContext & Context)
```

AST · строки 736–745

```
738 Объявляет — FNDIVelocityGridData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID());
740 Если (ProxyData != nullptr && ProxyData->DestinationGridBuffer != nullptr && ProxyData->CurrentGridBuffer != nullptr)
742   Вызывает ClearTexture(Context.GetGraphBuilder(), ProxyData->DestinationGridBuffer, ProxyData->GridSize)
743   Вызывает ClearTexture(Context.GetGraphBuilder(), ProxyData->CurrentGridBuffer, ProxyData->GridSize)
```

<a id="sym-652179"></a>

## FNDIVelocityGridProxy::GetDispatchArgs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Private/Niagara/NiagaraDataInterfaceVelocityGrid.cpp, строка 747 · function

```
void FNDIVelocityGridProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

AST · строки 747–753

```
749 Если ( const FNDIVelocityGridData* ProxyData = SystemInstancesToProxyData.Find(Context.GetSystemInstanceID()) )
751   Вызывает Context.SetDirect(FIntVector(ProxyData->GridSize.X + 1, ProxyData->GridSize.Y + 1, ProxyData->GridSize.Z + 1))
```

<a id="sym-652180"></a>

## AGroomActor::GetReferencedContentObjects

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomActor.h, строка 26 · prototype

```
UE_API bool AGroomActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0650.md#sym-649991)

<a id="sym-652181"></a>

## AGroomActor::GetGroomComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomActor.h, строка 39 · function

```
class:UGroomComponent * AGroomActor::GetGroomComponent() const
```

AST · строки 39–39

```
39 Возвращает GroomComponent
```

<a id="sym-652182"></a>

## FHairGroupResources::FGuides::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 114 · function

```
bool FHairGroupResources::FGuides::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 114–114

```
114 Возвращает RestResource != nullptr
```

<a id="sym-652183"></a>

## FHairGroupResources::FGuides::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 117 · function

```
uint32 FHairGroupResources::FGuides::GetResourcesSize() const
```

AST · строки 117–122

```
119 Объявляет — uint32 Total = 0;
120 Если (RestResource)
120   Обновляет Total операцией += с RestResource->GetResourcesSize()
121 Возвращает Total
```

<a id="sym-652184"></a>

## FHairGroupResources::FStrands::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 130 · function

```
bool FHairGroupResources::FStrands::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 130–130

```
130 Возвращает RestResource != nullptr
```

<a id="sym-652185"></a>

## FHairGroupResources::FStrands::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 133 · function

```
uint32 FHairGroupResources::FStrands::GetResourcesSize() const
```

AST · строки 133–143

```
135 Объявляет — uint32 Total = 0;
136 Если (RestResource)
136   Обновляет Total операцией += с RestResource->GetResourcesSize()
137 Если (InterpolationResource)
137   Обновляет Total операцией += с InterpolationResource->GetResourcesSize()
138 Если (ClusterResource)
138   Обновляет Total операцией += с ClusterResource->GetResourcesSize()
139 Ветка препроцессора — #if RHI_RAYTRACING
140   Если (RaytracingResource)
140     Обновляет Total операцией += с RaytracingResource->GetResourcesSize()
142 Возвращает Total
```

<a id="sym-652186"></a>

## FHairGroupResources::FCards::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 158 · function

```
uint32 FHairGroupResources::FCards::GetResourcesSize() const
```

AST · строки 158–166

```
160 Объявляет — uint32 Total = 0;
161 Перебор — for (const FLOD& LOD : LODs)
163   Обновляет Total операцией += с LOD.GetResourcesSize()
165 Возвращает Total
```

<a id="sym-652187"></a>

## FHairGroupResources::FCards::FLOD::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 171 · function

```
uint32 FHairGroupResources::FCards::FLOD::GetResourcesSize() const
```

AST · строки 171–182

```
173 Объявляет — uint32 Total = 0;
174 Если (RestResource)
174   Обновляет Total операцией += с RestResource->GetResourcesSize()
175 Если (InterpolationResource)
175   Обновляет Total операцией += с InterpolationResource->GetResourcesSize()
176 Если (GuideRestResource)
176   Обновляет Total операцией += с GuideRestResource->GetResourcesSize()
177 Если (GuideInterpolationResource)
177   Обновляет Total операцией += с GuideInterpolationResource->GetResourcesSize()
178 Ветка препроцессора — #if RHI_RAYTRACING
179   Если (RaytracingResource)
179     Обновляет Total операцией += с RaytracingResource->GetResourcesSize()
181 Возвращает Total
```

<a id="sym-652188"></a>

## FHairGroupResources::FCards::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 184 · function

```
bool FHairGroupResources::FCards::FLOD::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 184–184

```
184 Возвращает RestResource != nullptr
```

<a id="sym-652189"></a>

## FHairGroupResources::FMeshes::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 202 · function

```
uint32 FHairGroupResources::FMeshes::GetResourcesSize() const
```

AST · строки 202–210

```
204 Объявляет — uint32 Total = 0;
205 Перебор — for (const FLOD& LOD : LODs)
207   Обновляет Total операцией += с LOD.GetResourcesSize()
209 Возвращает Total
```

<a id="sym-652190"></a>

## FHairGroupResources::FMeshes::FLOD::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 215 · function

```
uint32 FHairGroupResources::FMeshes::FLOD::GetResourcesSize() const
```

AST · строки 215–223

```
217 Объявляет — uint32 Total = 0;
218 Если (RestResource)
218   Обновляет Total операцией += с RestResource->GetResourcesSize()
219 Ветка препроцессора — #if RHI_RAYTRACING
220   Если (RaytracingResource)
220     Обновляет Total операцией += с RaytracingResource->GetResourcesSize()
222 Возвращает Total
```

<a id="sym-652191"></a>

## FHairGroupResources::FMeshes::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 225 · function

```
bool FHairGroupResources::FMeshes::FLOD::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 225–225

```
225 Возвращает RestResource != nullptr
```

<a id="sym-652192"></a>

## GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 242 · function

```
uint32 GetDataSize(const FHairStrandsBulkData & BulkData)
```

AST · строки 242–253

```
244 Объявляет — uint32 Total = 0;
245 Обновляет Total операцией += с BulkData.Data.Positions.IsBulkDataLoaded() ? BulkData.Data.Positions.GetBulkDataSize() : 0
246 Обновляет Total операцией += с BulkData.Data.CurveAttributes.IsBulkDataLoaded() ? BulkData.Data.CurveAttributes.GetBulkDataSize() : 0
247 Обновляет Total операцией += с BulkData.Data.PointAttributes.IsBulkDataLoaded() ? BulkData.Data.PointAttributes.GetBulkDataSize() : 0
248 Обновляет Total операцией += с BulkData.Data.Curves.IsBulkDataLoaded() ? BulkData.Data.Curves.GetBulkDataSize(): 0
249 Обновляет Total операцией += с BulkData.Data.PointToCurve.IsBulkDataLoaded() ? BulkData.Data.PointToCurve.GetBulkDataSize() : 0
250 Обновляет Total операцией += с BulkData.Data.CurveMapping.IsBulkDataLoaded() ? BulkData.Data.CurveMapping.GetBulkDataSize() : 0
251 Обновляет Total операцией += с BulkData.Data.PointMapping.IsBulkDataLoaded() ? BulkData.Data.PointMapping.GetBulkDataSize() : 0
252 Возвращает Total
```

<a id="sym-652193"></a>

## GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 255 · function

```
uint32 GetDataSize(const FHairStrandsInterpolationBulkData & InterpolationBulkData)
```

AST · строки 255–261

```
257 Объявляет — uint32 Total = 0;
258 Обновляет Total операцией += с InterpolationBulkData.Data.CurveInterpolation.IsBulkDataLoaded()? InterpolationBulkData.Data.CurveInterpolation.GetBulkDataSize() : 0
259 Обновляет Total операцией += с InterpolationBulkData.Data.PointInterpolation.IsBulkDataLoaded()? InterpolationBulkData.Data.PointInterpolation.GetBulkDataSize() : 0
260 Возвращает Total
```

<a id="sym-652194"></a>

## FHairGroupPlatformData::FGuides::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 267 · function

```
bool FHairGroupPlatformData::FGuides::HasValidData() const
```

AST · строки 267–267

```
267 Возвращает BulkData.GetNumPoints() > 0
```

<a id="sym-652195"></a>

## FHairGroupPlatformData::FGuides::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 268 · function

```
const FBox & FHairGroupPlatformData::FGuides::GetBounds() const
```

Возвращает результат BulkData.GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 268–268

```
268 Возвращает BulkData.GetBounds()
```

<a id="sym-652196"></a>

## FHairGroupPlatformData::FGuides::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 269 · function

```
uint32 FHairGroupPlatformData::FGuides::GetDataSize() const
```

AST · строки 269–269

```
269 Возвращает ::GetDataSize(BulkData)
```

<a id="sym-652197"></a>

## FHairGroupPlatformData::FStrands::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 275 · function

```
bool FHairGroupPlatformData::FStrands::HasValidData() const
```

AST · строки 275–275

```
275 Возвращает BulkData.GetNumPoints() > 0
```

<a id="sym-652198"></a>

## FHairGroupPlatformData::FStrands::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 276 · function

```
const FBox & FHairGroupPlatformData::FStrands::GetBounds() const
```

Возвращает результат BulkData.GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–276

```
276 Возвращает BulkData.GetBounds()
```

<a id="sym-652199"></a>

## FHairGroupPlatformData::FStrands::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 278 · prototype

```
uint32 FHairGroupPlatformData::FStrands::GetDataSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650013)

<a id="sym-652200"></a>

## FHairGroupPlatformData::FCards::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 291 · function

```
bool FHairGroupPlatformData::FCards::HasValidData() const
```

AST · строки 291–299

```
293 Перебор — for (const FLOD& LOD : LODs)
295   Если (LOD.HasValidData())
296     Возвращает true
298 Возвращает false
```

<a id="sym-652201"></a>

## FHairGroupPlatformData::FCards::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 301 · function

```
bool FHairGroupPlatformData::FCards::HasValidData(uint32 LODIt) const
```

AST · строки 301–301

```
301 Возвращает LODIt < uint32(LODs.Num()) && LODs[LODIt].HasValidData()
```

<a id="sym-652202"></a>

## FHairGroupPlatformData::FCards::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 302 · function

```
bool FHairGroupPlatformData::FCards::IsValid(uint32 LODIt) const
```

AST · строки 302–302

```
302 Возвращает LODIt < uint32(LODs.Num()) && LODs[LODIt].IsValid()
```

<a id="sym-652203"></a>

## FHairGroupPlatformData::FCards::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 303 · function

```
FBox FHairGroupPlatformData::FCards::GetBounds() const
```

AST · строки 303–310

```
305 Перебор — for (const FLOD& LOD : LODs)
307   Если (LOD.IsValid())
307     Возвращает LOD.BulkData.Header.BoundingBox
309 Возвращает FBox()
```

<a id="sym-652204"></a>

## FHairGroupPlatformData::FCards::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 312 · function

```
uint32 FHairGroupPlatformData::FCards::GetDataSize() const
```

AST · строки 312–320

```
314 Объявляет — uint32 Total = 0;
315 Перебор — for (const FLOD& LOD : LODs)
317   Обновляет Total операцией += с LOD.GetDataSize()
319 Возвращает Total
```

<a id="sym-652205"></a>

## FHairGroupPlatformData::FCards::FLOD::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 324 · function

```
uint32 FHairGroupPlatformData::FCards::FLOD::GetDataSize() const
```

AST · строки 324–336

```
326 Объявляет — uint32 Total = 0;
327 Обновляет Total операцией += с BulkData.Positions.GetAllocatedSize()
328 Обновляет Total операцией += с BulkData.Normals.GetAllocatedSize()
329 Обновляет Total операцией += с BulkData.UVs.GetAllocatedSize()
330 Обновляет Total операцией += с BulkData.VertexColors.GetAllocatedSize()
331 Обновляет Total операцией += с BulkData.Indices.GetAllocatedSize()
332 Обновляет Total операцией += с InterpolationBulkData.Interpolation.GetAllocatedSize()
333 Обновляет Total операцией += с ::GetDataSize(GuideBulkData)
334 Обновляет Total операцией += с ::GetDataSize(GuideInterpolationBulkData)
335 Возвращает Total
```

<a id="sym-652206"></a>

## FHairGroupPlatformData::FCards::FLOD::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 338 · function

```
bool FHairGroupPlatformData::FCards::FLOD::HasValidData() const
```

Возвращает результат BulkData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает BulkData.IsValid()
```

<a id="sym-652207"></a>

## FHairGroupPlatformData::FCards::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 339 · function

```
bool FHairGroupPlatformData::FCards::FLOD::IsValid() const
```

Возвращает результат BulkData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает BulkData.IsValid()
```

<a id="sym-652208"></a>

## FHairGroupPlatformData::FMeshes::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 354 · function

```
bool FHairGroupPlatformData::FMeshes::HasValidData() const
```

AST · строки 354–362

```
356 Перебор — for (const FLOD& LOD : LODs)
358   Если (LOD.HasValidData())
359     Возвращает true
361 Возвращает false
```

<a id="sym-652209"></a>

## FHairGroupPlatformData::FMeshes::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 363 · function

```
bool FHairGroupPlatformData::FMeshes::HasValidData(uint32 LODIt) const
```

AST · строки 363–363

```
363 Возвращает LODIt < uint32(LODs.Num()) && LODs[LODIt].HasValidData()
```

<a id="sym-652210"></a>

## FHairGroupPlatformData::FMeshes::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 364 · function

```
bool FHairGroupPlatformData::FMeshes::IsValid(uint32 LODIt) const
```

AST · строки 364–364

```
364 Возвращает LODIt < uint32(LODs.Num()) && LODs[LODIt].IsValid()
```

<a id="sym-652211"></a>

## FHairGroupPlatformData::FMeshes::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 365 · function

```
FBox FHairGroupPlatformData::FMeshes::GetBounds() const
```

AST · строки 365–372

```
367 Перебор — for (const FLOD& LOD : LODs)
369   Если (LOD.IsValid())
369     Возвращает LOD.BulkData.Header.BoundingBox
371 Возвращает FBox()
```

<a id="sym-652212"></a>

## FHairGroupPlatformData::FMeshes::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 374 · function

```
uint32 FHairGroupPlatformData::FMeshes::GetDataSize() const
```

AST · строки 374–382

```
376 Объявляет — uint32 Total = 0;
377 Перебор — for (const FLOD& LOD : LODs)
379   Обновляет Total операцией += с LOD.GetDataSize()
381 Возвращает Total
```

<a id="sym-652213"></a>

## FHairGroupPlatformData::FMeshes::FLOD::GetDataSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 386 · function

```
uint32 FHairGroupPlatformData::FMeshes::FLOD::GetDataSize() const
```

AST · строки 386–395

```
388 Объявляет — uint32 Total = 0;
389 Обновляет Total операцией += с BulkData.Positions.GetAllocatedSize()
390 Обновляет Total операцией += с BulkData.Normals.GetAllocatedSize()
391 Обновляет Total операцией += с BulkData.UVs.GetAllocatedSize()
392 Обновляет Total операцией += с BulkData.VertexColors.GetAllocatedSize()
393 Обновляет Total операцией += с BulkData.Indices.GetAllocatedSize()
394 Возвращает Total
```

<a id="sym-652214"></a>

## FHairGroupPlatformData::FMeshes::FLOD::HasValidData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 397 · function

```
bool FHairGroupPlatformData::FMeshes::FLOD::HasValidData() const
```

Возвращает результат BulkData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает BulkData.IsValid()
```

<a id="sym-652215"></a>

## FHairGroupPlatformData::FMeshes::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 398 · function

```
bool FHairGroupPlatformData::FMeshes::FLOD::IsValid() const
```

Возвращает результат BulkData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает BulkData.IsValid()
```

<a id="sym-652216"></a>

## FHairDescriptionGroup::GetHairAttributes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 417 · function

```
uint32 FHairDescriptionGroup::GetHairAttributes() const
```

AST · строки 417–417

```
417 Возвращает Strands.GetAttributes() | Guides.GetAttributes()
```

<a id="sym-652217"></a>

## FHairDescriptionGroup::GetHairAttributeFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 418 · function

```
uint32 FHairDescriptionGroup::GetHairAttributeFlags() const
```

AST · строки 418–418

```
418 Возвращает Strands.GetAttributeFlags() | Guides.GetAttributeFlags()
```

<a id="sym-652218"></a>

## FHairDescriptionGroups::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 425 · prototype

```
bool FHairDescriptionGroups::IsValid() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650163)

<a id="sym-652219"></a>

## UGroomAsset::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 474 · prototype

```
UGroomAsset::DECLARE_MULTICAST_DELEGATE(FOnGroomAssetChanged)
```

Явное объявление · строки 474–474

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroomAssetChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-652220"></a>

## UGroomAsset::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 475 · prototype

```
UGroomAsset::DECLARE_MULTICAST_DELEGATE(FOnGroomAssetResourcesChanged)
```

Явное объявление · строки 475–475

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroomAssetResourcesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-652221"></a>

## UGroomAsset::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 476 · prototype

```
UGroomAsset::DECLARE_MULTICAST_DELEGATE(FOnGroomAsyncLoadFinished)
```

Явное объявление · строки 476–476

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroomAsyncLoadFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-652222"></a>

## UGroomAsset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 477 · prototype

```
UGroomAsset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCreateGroomDataflow,UGroomAsset *)
```

Явное объявление · строки 477–477

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateGroomDataflow,UGroomAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-652223"></a>

## UGroomAsset::GetDataflowBuilderCategoryName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 493 · function

```
FName UGroomAsset::GetDataflowBuilderCategoryName()
```

Возвращает результат FName с аргументами "HairDataflow". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает FName("HairDataflow")
```

<a id="sym-652224"></a>

## UGroomAsset::CreateGroomDataflow

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 497 · function

```
void UGroomAsset::CreateGroomDataflow()
```

AST · строки 497–502

```
499 Ветка препроцессора — #if WITH_EDITOR
500   Вызывает OnCreateGroomDataflow.Broadcast(this)
```

<a id="sym-652225"></a>

## UGroomAsset::UsesNanite

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 584 · prototype

```
bool UGroomAsset::UsesNanite() const
```

[Разбор связанной реализации](symbols-0650.md#sym-650000)

<a id="sym-652226"></a>

## UGroomAsset::GetRenderData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 585 · prototype

```
FGroomAssetRenderData * UGroomAsset::GetRenderData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650001)

<a id="sym-652227"></a>

## UGroomAsset::GetRenderData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 586 · prototype

```
const FGroomAssetRenderData * UGroomAsset::GetRenderData() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650002)

<a id="sym-652228"></a>

## UGroomAsset::HasValidNaniteData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 588 · prototype

```
bool UGroomAsset::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650004)

<a id="sym-652229"></a>

## UGroomAsset::HasNaniteFallbackMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 589 · prototype

```
bool UGroomAsset::HasNaniteFallbackMesh(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650005)

<a id="sym-652230"></a>

## UGroomAsset::ClearAllCachedCookedPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 591 · prototype

```
UE_API void UGroomAsset::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650006)

<a id="sym-652231"></a>

## UGroomAsset::GetNaniteAuditMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 593 · prototype

```
UMaterialInterface * UGroomAsset::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650007)

<a id="sym-652232"></a>

## UGroomAsset::GetNaniteMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 594 · prototype

```
const Nanite::FMaterialAudit * UGroomAsset::GetNaniteMaterials() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650008)

<a id="sym-652233"></a>

## UGroomAsset::SetRenderData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 597 · prototype

```
void UGroomAsset::SetRenderData(TUniquePtr<class FGroomAssetRenderData> && InRenderData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650003)

<a id="sym-652234"></a>

## UGroomAsset::GetDataflowSettingsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 607 · prototype

```
UE_API FName UGroomAsset::GetDataflowSettingsMemberName()
```

Комментарий исходника

```
Static member to retrieve the member name
```

<a id="sym-652235"></a>

## UGroomAsset::GetDataflowSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 610 · function

```
const FGroomDataflowSettings & UGroomAsset::GetDataflowSettings() const
```

Границы Ctags · строки 610–610

```
610 Возвращает DataflowSettings
```

<a id="sym-652236"></a>

## UGroomAsset::GetDataflowSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 613 · function

```
FGroomDataflowSettings & UGroomAsset::GetDataflowSettings()
```

Границы Ctags · строки 613–613

```
613 Возвращает DataflowSettings
```

<a id="sym-652237"></a>

## UGroomAsset::SetDataflowSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 616 · function

```
void UGroomAsset::SetDataflowSettings(const FGroomDataflowSettings & InDataflowSettings)
```

Выполняет присваивание DataflowSettings из InDataflowSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 616–616

```
616 Записывает в DataflowSettings значение InDataflowSettings
```

<a id="sym-652238"></a>

## UGroomAsset::GetHairGroupsRenderingMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 618 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsRenderingMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652239"></a>

## UGroomAsset::GetHairGroupsRendering

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 619 · prototype

```
UE_API TArray<FHairGroupsRendering> & UGroomAsset::GetHairGroupsRendering()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2248](symbols-0651.md#sym-650101) · [строка 2324](symbols-0651.md#sym-650102)

<a id="sym-652240"></a>

## UGroomAsset::SetHairGroupsRendering

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 620 · prototype

```
UE_API void UGroomAsset::SetHairGroupsRendering(const TArray<FHairGroupsRendering> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652241"></a>

## UGroomAsset::GetHairGroupsRendering

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 621 · prototype

```
UE_API const TArray<FHairGroupsRendering> & UGroomAsset::GetHairGroupsRendering() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2248](symbols-0651.md#sym-650101) · [строка 2324](symbols-0651.md#sym-650102)

<a id="sym-652242"></a>

## UGroomAsset::GetHairGroupsPhysicsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 623 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsPhysicsMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652243"></a>

## UGroomAsset::GetHairGroupsPhysics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 624 · prototype

```
UE_API TArray<FHairGroupsPhysics> & UGroomAsset::GetHairGroupsPhysics()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2236](symbols-0651.md#sym-650101) · [строка 2323](symbols-0651.md#sym-650102) · [строка 3793](symbols-0651.md#sym-650158)

<a id="sym-652244"></a>

## UGroomAsset::SetHairGroupsPhysics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 625 · prototype

```
UE_API void UGroomAsset::SetHairGroupsPhysics(const TArray<FHairGroupsPhysics> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652245"></a>

## UGroomAsset::GetHairGroupsPhysics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 626 · prototype

```
UE_API const TArray<FHairGroupsPhysics> & UGroomAsset::GetHairGroupsPhysics() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2236](symbols-0651.md#sym-650101) · [строка 2323](symbols-0651.md#sym-650102) · [строка 3793](symbols-0651.md#sym-650158)

<a id="sym-652246"></a>

## UGroomAsset::GetHairGroupsInterpolationMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 628 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsInterpolationMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652247"></a>

## UGroomAsset::GetHairGroupsInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 629 · prototype

```
UE_API TArray<FHairGroupsInterpolation> & UGroomAsset::GetHairGroupsInterpolation()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2260](symbols-0651.md#sym-650101) · [строка 2325](symbols-0651.md#sym-650102) · [строка 3778](symbols-0651.md#sym-650157)

<a id="sym-652248"></a>

## UGroomAsset::SetHairGroupsInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 630 · prototype

```
UE_API void UGroomAsset::SetHairGroupsInterpolation(const TArray<FHairGroupsInterpolation> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652249"></a>

## UGroomAsset::GetHairGroupsInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 631 · prototype

```
UE_API const TArray<FHairGroupsInterpolation> & UGroomAsset::GetHairGroupsInterpolation() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2260](symbols-0651.md#sym-650101) · [строка 2325](symbols-0651.md#sym-650102) · [строка 3778](symbols-0651.md#sym-650157)

<a id="sym-652250"></a>

## UGroomAsset::GetHairGroupsLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 633 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652251"></a>

## UGroomAsset::GetHairGroupsLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 634 · prototype

```
UE_API TArray<FHairGroupsLOD> & UGroomAsset::GetHairGroupsLOD()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2272](symbols-0651.md#sym-650101) · [строка 2326](symbols-0651.md#sym-650102) · [строка 3746](symbols-0651.md#sym-650153) · [строка 3755](symbols-0651.md#sym-650154)

<a id="sym-652252"></a>

## UGroomAsset::SetHairGroupsLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 635 · prototype

```
UE_API void UGroomAsset::SetHairGroupsLOD(const TArray<FHairGroupsLOD> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652253"></a>

## UGroomAsset::GetHairGroupsLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 636 · prototype

```
UE_API const TArray<FHairGroupsLOD> & UGroomAsset::GetHairGroupsLOD() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2272](symbols-0651.md#sym-650101) · [строка 2326](symbols-0651.md#sym-650102) · [строка 3746](symbols-0651.md#sym-650153) · [строка 3755](symbols-0651.md#sym-650154)

<a id="sym-652254"></a>

## UGroomAsset::GetHairGroupsCardsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 638 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsCardsMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652255"></a>

## UGroomAsset::GetHairGroupsCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 639 · prototype

```
UE_API TArray<FHairGroupsCardsSourceDescription> & UGroomAsset::GetHairGroupsCards()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1818](symbols-0651.md#sym-650080)

<a id="sym-652256"></a>

## UGroomAsset::SetHairGroupsCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 640 · prototype

```
UE_API void UGroomAsset::SetHairGroupsCards(const TArray<FHairGroupsCardsSourceDescription> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652257"></a>

## UGroomAsset::GetHairGroupsCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 641 · prototype

```
UE_API const TArray<FHairGroupsCardsSourceDescription> & UGroomAsset::GetHairGroupsCards() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1818](symbols-0651.md#sym-650080)

<a id="sym-652258"></a>

## UGroomAsset::GetHairGroupsMeshesMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 643 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsMeshesMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652259"></a>

## UGroomAsset::GetHairGroupsMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 644 · prototype

```
UE_API TArray<FHairGroupsMeshesSourceDescription> & UGroomAsset::GetHairGroupsMeshes()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1826](symbols-0651.md#sym-650080)

<a id="sym-652260"></a>

## UGroomAsset::SetHairGroupsMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 645 · prototype

```
UE_API void UGroomAsset::SetHairGroupsMeshes(const TArray<FHairGroupsMeshesSourceDescription> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652261"></a>

## UGroomAsset::GetHairGroupsMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 646 · prototype

```
UE_API const TArray<FHairGroupsMeshesSourceDescription> & UGroomAsset::GetHairGroupsMeshes() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1826](symbols-0651.md#sym-650080)

<a id="sym-652262"></a>

## UGroomAsset::GetHairGroupsMaterialsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 648 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsMaterialsMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652263"></a>

## UGroomAsset::GetHairGroupsMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 649 · prototype

```
UE_API TArray<FHairGroupsMaterial> & UGroomAsset::GetHairGroupsMaterials()
```

Реализация для этой записи пока не установлена.

<a id="sym-652264"></a>

## UGroomAsset::SetHairGroupsMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 650 · prototype

```
UE_API void UGroomAsset::SetHairGroupsMaterials(const TArray<FHairGroupsMaterial> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652265"></a>

## UGroomAsset::GetHairGroupsMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 651 · prototype

```
UE_API const TArray<FHairGroupsMaterial> & UGroomAsset::GetHairGroupsMaterials() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652266"></a>

## UGroomAsset::GetEnableGlobalInterpolationMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 653 · prototype

```
UE_API FName UGroomAsset::GetEnableGlobalInterpolationMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652267"></a>

## UGroomAsset::GetEnableGlobalInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 654 · prototype

```
UE_API bool UGroomAsset::GetEnableGlobalInterpolation() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3817](symbols-0651.md#sym-650159)

<a id="sym-652268"></a>

## UGroomAsset::SetEnableGlobalInterpolation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 655 · prototype

```
UE_API void UGroomAsset::SetEnableGlobalInterpolation(bool In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652269"></a>

## UGroomAsset::GetEnableSimulationCacheMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 657 · prototype

```
UE_API FName UGroomAsset::GetEnableSimulationCacheMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652270"></a>

## UGroomAsset::GetEnableSimulationCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 658 · prototype

```
UE_API bool UGroomAsset::GetEnableSimulationCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652271"></a>

## UGroomAsset::SetEnableSimulationCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 659 · prototype

```
UE_API void UGroomAsset::SetEnableSimulationCache(bool In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4301](symbols-0651.md#sym-650207)

<a id="sym-652272"></a>

## UGroomAsset::GetHairInterpolationTypeMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 661 · prototype

```
UE_API FName UGroomAsset::GetHairInterpolationTypeMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652273"></a>

## UGroomAsset::GetHairInterpolationType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 662 · prototype

```
UE_API EGroomInterpolationType UGroomAsset::GetHairInterpolationType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652274"></a>

## UGroomAsset::SetHairInterpolationType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 663 · prototype

```
UE_API void UGroomAsset::SetHairInterpolationType(EGroomInterpolationType In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652275"></a>

## UGroomAsset::GetRiggedSkeletalMeshMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 665 · prototype

```
UE_API FName UGroomAsset::GetRiggedSkeletalMeshMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652276"></a>

## UGroomAsset::GetRiggedSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 666 · prototype

```
UE_API USkeletalMesh * UGroomAsset::GetRiggedSkeletalMesh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652277"></a>

## UGroomAsset::SetRiggedSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 667 · prototype

```
UE_API void UGroomAsset::SetRiggedSkeletalMesh(USkeletalMesh * In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1901](symbols-0651.md#sym-650080)

<a id="sym-652278"></a>

## UGroomAsset::GetDeformedGroupSectionsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 669 · prototype

```
UE_API FName UGroomAsset::GetDeformedGroupSectionsMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652279"></a>

## UGroomAsset::GetDeformedGroupSections

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 670 · prototype

```
UE_API TArray<int32> & UGroomAsset::GetDeformedGroupSections()
```

Реализация для этой записи пока не установлена.

<a id="sym-652280"></a>

## UGroomAsset::SetDeformedGroupSections

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 671 · prototype

```
UE_API void UGroomAsset::SetDeformedGroupSections(const TArray<int32> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652281"></a>

## UGroomAsset::GetDeformedGroupSections

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 672 · prototype

```
UE_API const TArray<int32> & UGroomAsset::GetDeformedGroupSections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652282"></a>

## UGroomAsset::GetMinLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 674 · prototype

```
UE_API FName UGroomAsset::GetMinLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652283"></a>

## UGroomAsset::GetMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 675 · prototype

```
UE_API FPerPlatformInt UGroomAsset::GetMinLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652284"></a>

## UGroomAsset::SetMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 676 · prototype

```
UE_API void UGroomAsset::SetMinLOD(FPerPlatformInt In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1012](symbols-0651.md#sym-650046)

<a id="sym-652285"></a>

## UGroomAsset::GetDisableBelowMinLodStrippingMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 678 · prototype

```
UE_API FName UGroomAsset::GetDisableBelowMinLodStrippingMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652286"></a>

## UGroomAsset::GetDisableBelowMinLodStripping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 679 · prototype

```
UE_API FPerPlatformBool UGroomAsset::GetDisableBelowMinLodStripping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652287"></a>

## UGroomAsset::SetDisableBelowMinLodStripping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 680 · prototype

```
UE_API void UGroomAsset::SetDisableBelowMinLodStripping(FPerPlatformBool In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1013](symbols-0651.md#sym-650046)

<a id="sym-652288"></a>

## UGroomAsset::GetEffectiveLODBiasMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 682 · prototype

```
UE_API FName UGroomAsset::GetEffectiveLODBiasMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652289"></a>

## UGroomAsset::GetEffectiveLODBias

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 683 · prototype

```
UE_API TArray<float> & UGroomAsset::GetEffectiveLODBias()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2306](symbols-0651.md#sym-650101) · [строка 2328](symbols-0651.md#sym-650102)

<a id="sym-652290"></a>

## UGroomAsset::SetEffectiveLODBias

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 684 · prototype

```
UE_API void UGroomAsset::SetEffectiveLODBias(const TArray<float> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652291"></a>

## UGroomAsset::GetEffectiveLODBias

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 685 · prototype

```
UE_API const TArray<float> & UGroomAsset::GetEffectiveLODBias() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2306](symbols-0651.md#sym-650101) · [строка 2328](symbols-0651.md#sym-650102)

<a id="sym-652292"></a>

## UGroomAsset::GetHairGroupsPlatformDataMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 687 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsPlatformDataMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652293"></a>

## UGroomAsset::GetHairGroupsPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 688 · prototype

```
UE_API TArray<FHairGroupPlatformData> & UGroomAsset::GetHairGroupsPlatformData()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1976](symbols-0651.md#sym-650086) · [строка 2222](symbols-0651.md#sym-650101) · [строка 2321](symbols-0651.md#sym-650102) · [строка 2973](symbols-0651.md#sym-650128)

<a id="sym-652294"></a>

## UGroomAsset::GetHairGroupsPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 689 · prototype

```
UE_API const TArray<FHairGroupPlatformData> & UGroomAsset::GetHairGroupsPlatformData() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1976](symbols-0651.md#sym-650086) · [строка 2222](symbols-0651.md#sym-650101) · [строка 2321](symbols-0651.md#sym-650102) · [строка 2973](symbols-0651.md#sym-650128)

<a id="sym-652295"></a>

## UGroomAsset::SetHairGroupsPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 690 · prototype

```
UE_API void UGroomAsset::SetHairGroupsPlatformData(const TArray<FHairGroupPlatformData> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652296"></a>

## UGroomAsset::GetHairGroupsInfoMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 692 · prototype

```
UE_API FName UGroomAsset::GetHairGroupsInfoMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652297"></a>

## UGroomAsset::GetHairGroupsInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 693 · prototype

```
UE_API TArray<FHairGroupInfoWithVisibility> & UGroomAsset::GetHairGroupsInfo()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1328](symbols-0651.md#sym-650063) · [строка 2293](symbols-0651.md#sym-650101) · [строка 2327](symbols-0651.md#sym-650102)

<a id="sym-652298"></a>

## UGroomAsset::GetHairGroupsInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 694 · prototype

```
UE_API const TArray<FHairGroupInfoWithVisibility> & UGroomAsset::GetHairGroupsInfo() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1328](symbols-0651.md#sym-650063) · [строка 2293](symbols-0651.md#sym-650101) · [строка 2327](symbols-0651.md#sym-650102)

<a id="sym-652299"></a>

## UGroomAsset::SetHairGroupsInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 695 · prototype

```
UE_API void UGroomAsset::SetHairGroupsInfo(const TArray<FHairGroupInfoWithVisibility> & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-652300"></a>

## UGroomAsset::GetHairGroupsResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 697 · prototype

```
UE_API const TArray<FHairGroupResources> & UGroomAsset::GetHairGroupsResources() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1661](symbols-0651.md#sym-650067) · [строка 2229](symbols-0651.md#sym-650101) · [строка 2322](symbols-0651.md#sym-650102)

<a id="sym-652301"></a>

## UGroomAsset::GetHairGroupsResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 698 · prototype

```
UE_API TArray<FHairGroupResources> & UGroomAsset::GetHairGroupsResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650196)

<a id="sym-652302"></a>

## UGroomAsset::GetLODModeMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 700 · prototype

```
UE_API FName UGroomAsset::GetLODModeMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652303"></a>

## UGroomAsset::GetLODMode

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 701 · prototype

```
UE_API EGroomLODMode UGroomAsset::GetLODMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652304"></a>

## UGroomAsset::GetAutoLODBiasMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 703 · prototype

```
UE_API FName UGroomAsset::GetAutoLODBiasMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652305"></a>

## UGroomAsset::GetAutoLODBias

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 705 · prototype

```
UE_API float UGroomAsset::GetAutoLODBias() const
```

Комментарий исходника

```
Return the asset Auto LOD Bias
```

<a id="sym-652306"></a>

## UGroomAsset::GetAutoLODBias

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 708 · prototype

```
UE_API float UGroomAsset::GetAutoLODBias(int32 InGroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650203)

Комментарий исходника

```
Return the group Auto LOD Bias, which combines both the asset's bias, and the group bias
```

<a id="sym-652307"></a>

## UGroomAsset::GetResourceSizeEx

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 713 · prototype

```
UE_API void UGroomAsset::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0651.md#sym-650176)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-652308"></a>

## UGroomAsset::PostLoad

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 714 · prototype

```
UE_API void UGroomAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0651.md#sym-650067)

<a id="sym-652309"></a>

## UGroomAsset::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 715 · prototype

```
UE_API void UGroomAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0651.md#sym-650071)

<a id="sym-652310"></a>

## UGroomAsset::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 716 · prototype

```
UE_API void UGroomAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650044)

<a id="sym-652311"></a>

## UGroomAsset::CreateDataflowContent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 719 · prototype

```
UE_API TObjectPtr<UDataflowBaseContent> UGroomAsset::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-0651.md#sym-650204)

Комментарий исходника

```
~ Begin IDataflowContentOwner interface
```

<a id="sym-652312"></a>

## UGroomAsset::WriteDataflowContent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 720 · prototype

```
UE_API void UGroomAsset::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650205)

<a id="sym-652313"></a>

## UGroomAsset::ReadDataflowContent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 721 · prototype

```
UE_API void UGroomAsset::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650206)

<a id="sym-652314"></a>

## UGroomAsset::GetDataflowInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 725 · function

```
const FDataflowInstance & UGroomAsset::GetDataflowInstance() const
```

Границы Ctags · строки 725–725

```
725 Возвращает DataflowSettings
```

<a id="sym-652315"></a>

## UGroomAsset::GetDataflowInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 726 · function

```
FDataflowInstance & UGroomAsset::GetDataflowInstance()
```

Границы Ctags · строки 726–726

```
726 Возвращает DataflowSettings
```

<a id="sym-652316"></a>

## UGroomAsset::GetOnGroomAssetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 730 · function

```
FOnGroomAssetChanged & UGroomAsset::GetOnGroomAssetChanged()
```

Границы Ctags · строки 730–730

```
730 Возвращает OnGroomAssetChanged
```

<a id="sym-652317"></a>

## UGroomAsset::GetOnGroomAssetResourcesChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 731 · function

```
FOnGroomAssetResourcesChanged & UGroomAsset::GetOnGroomAssetResourcesChanged()
```

Границы Ctags · строки 731–731

```
731 Возвращает OnGroomAssetResourcesChanged
```

<a id="sym-652318"></a>

## UGroomAsset::GetOnGroomAsyncLoadFinished

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 732 · function

```
FOnGroomAsyncLoadFinished & UGroomAsset::GetOnGroomAsyncLoadFinished()
```

Границы Ctags · строки 732–732

```
732 Возвращает OnGroomAsyncLoadFinished
```

<a id="sym-652319"></a>

## UGroomAsset::GetOnCreateGroomDataflow

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 733 · function

```
FOnCreateGroomDataflow & UGroomAsset::GetOnCreateGroomDataflow()
```

Границы Ctags · строки 733–733

```
733 Возвращает OnCreateGroomDataflow
```

<a id="sym-652320"></a>

## UGroomAsset::Modify

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 736 · prototype

```
UE_API bool UGroomAsset::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650079)

Комментарий исходника

```
Part of Uobject interface
```

<a id="sym-652321"></a>

## UGroomAsset::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 737 · prototype

```
UE_API void UGroomAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650080)

<a id="sym-652322"></a>

## UGroomAsset::GetAssetRegistryTags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 751 · prototype

```
UE_API void UGroomAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650083)

Комментарий исходника

```
Retrieve the asset tags
```

<a id="sym-652323"></a>

## UGroomAsset::GetAssetRegistryTags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 753 · prototype

```
UE_API void UGroomAsset::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650082)

<a id="sym-652324"></a>

## UGroomAsset::PostInitProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 756 · prototype

```
UE_API void UGroomAsset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0651.md#sym-650084)

Комментарий исходника

```
Part of Uobject interface
```

<a id="sym-652325"></a>

## UGroomAsset::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 760 · function

```
bool UGroomAsset::IsValid() const
```

AST · строки 760–760

```
760 Возвращает bIsInitialized
```

<a id="sym-652326"></a>

## UGroomAsset::SetStableRasterization

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 763 · prototype

```
UE_API void UGroomAsset::SetStableRasterization(bool bEnable)
```

[Разбор связанной реализации](symbols-0651.md#sym-650103)

Комментарий исходника

```
Helper functions for setting options on all hair groups
```

<a id="sym-652327"></a>

## UGroomAsset::SetScatterSceneLighting

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 764 · prototype

```
UE_API void UGroomAsset::SetScatterSceneLighting(bool Enable)
```

[Разбор связанной реализации](symbols-0651.md#sym-650104)

<a id="sym-652328"></a>

## UGroomAsset::SetHairWidth

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 765 · prototype

```
UE_API void UGroomAsset::SetHairWidth(float Width)
```

[Разбор связанной реализации](symbols-0651.md#sym-650105)

<a id="sym-652329"></a>

## UGroomAsset::InitResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 768 · prototype

```
UE_API void UGroomAsset::InitResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650057)

Комментарий исходника

```
Initialize/Update/Release resources.
```

<a id="sym-652330"></a>

## UGroomAsset::InitGuideResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 769 · prototype

```
UE_API void UGroomAsset::InitGuideResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650141)

<a id="sym-652331"></a>

## UGroomAsset::InitStrandsResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 770 · prototype

```
UE_API void UGroomAsset::InitStrandsResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650149)

<a id="sym-652332"></a>

## UGroomAsset::InitCardsResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 771 · prototype

```
UE_API void UGroomAsset::InitCardsResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650151)

<a id="sym-652333"></a>

## UGroomAsset::InitMeshesResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 772 · prototype

```
UE_API void UGroomAsset::InitMeshesResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650152)

<a id="sym-652334"></a>

## UGroomAsset::UpdateResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 774 · prototype

```
UE_API void UGroomAsset::UpdateResource()
```

[Разбор связанной реализации](symbols-0651.md#sym-650056)

<a id="sym-652335"></a>

## UGroomAsset::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 776 · prototype

```
UE_API void UGroomAsset::ReleaseResource()
```

[Разбор связанной реализации](symbols-0651.md#sym-650058)

<a id="sym-652336"></a>

## UGroomAsset::ReleaseGuidesResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 777 · prototype

```
UE_API void UGroomAsset::ReleaseGuidesResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650059)

<a id="sym-652337"></a>

## UGroomAsset::ReleaseStrandsResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 778 · prototype

```
UE_API void UGroomAsset::ReleaseStrandsResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650060)

<a id="sym-652338"></a>

## UGroomAsset::ReleaseCardsResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 779 · prototype

```
UE_API void UGroomAsset::ReleaseCardsResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650061)

<a id="sym-652339"></a>

## UGroomAsset::ReleaseMeshesResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 780 · prototype

```
UE_API void UGroomAsset::ReleaseMeshesResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650062)

<a id="sym-652340"></a>

## UGroomAsset::SetNumGroup

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 782 · prototype

```
UE_API void UGroomAsset::SetNumGroup(uint32 InGroupCount,bool bResetGroupData=true,bool bResetOtherData=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650101)

<a id="sym-652341"></a>

## UGroomAsset::ClearNumGroup

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 783 · prototype

```
UE_API void UGroomAsset::ClearNumGroup(uint32 InGroupCount)
```

[Разбор связанной реализации](symbols-0651.md#sym-650102)

<a id="sym-652342"></a>

## UGroomAsset::AreGroupsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 785 · prototype

```
UE_API bool UGroomAsset::AreGroupsValid() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650100)

<a id="sym-652343"></a>

## UGroomAsset::GetNumHairGroups

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 786 · prototype

```
UE_API int32 UGroomAsset::GetNumHairGroups() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650086)

<a id="sym-652344"></a>

## UGroomAsset::GetLODCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 788 · prototype

```
UE_API int32 UGroomAsset::GetLODCount() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650164)

<a id="sym-652345"></a>

## UGroomAsset::StripLODs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 790 · prototype

```
UE_API void UGroomAsset::StripLODs(const TArray<int32> & LODsToKeep,bool bRebuildResources)
```

[Разбор связанной реализации](symbols-0651.md#sym-650165)

<a id="sym-652346"></a>

## UGroomAsset::HasDebugData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 794 · prototype

```
UE_API bool UGroomAsset::HasDebugData() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650166)

Комментарий исходника

```
Debug data for derived asset generation (strands textures, ...).
```

<a id="sym-652347"></a>

## UGroomAsset::CreateDebugData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 795 · prototype

```
UE_API void UGroomAsset::CreateDebugData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650167)

<a id="sym-652348"></a>

## UGroomAsset::CanRebuildFromDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 798 · prototype

```
UE_API bool UGroomAsset::CanRebuildFromDescription() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650099)

Комментарий исходника

```
Returns true if the asset has the HairDescription needed to recompute its groom data
```

<a id="sym-652349"></a>

## UGroomAsset::AddAssetUserData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 801 · prototype

```
UE_API void UGroomAsset::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650095)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-652350"></a>

## UGroomAsset::RemoveUserDataOfClass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 802 · prototype

```
UE_API void UGroomAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0651.md#sym-650097)

<a id="sym-652351"></a>

## UGroomAsset::GetAssetUserDataOfClass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 803 · prototype

```
UE_API UAssetUserData * UGroomAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0651.md#sym-650096)

<a id="sym-652352"></a>

## UGroomAsset::GetAssetUserDataArray

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 804 · prototype

```
UE_API const TArray<UAssetUserData * > * UGroomAsset::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650098)

<a id="sym-652353"></a>

## UGroomAsset::GetGeometryType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 807 · prototype

```
UE_API EGroomGeometryType UGroomAsset::GetGeometryType(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650153)

<a id="sym-652354"></a>

## UGroomAsset::GetBindingType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 808 · prototype

```
UE_API EGroomBindingType UGroomAsset::GetBindingType(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650154)

<a id="sym-652355"></a>

## UGroomAsset::IsVisible

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 809 · prototype

```
UE_API bool UGroomAsset::IsVisible(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650155)

<a id="sym-652356"></a>

## UGroomAsset::IsSimulationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 810 · prototype

```
UE_API bool UGroomAsset::IsSimulationEnable(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650158)

<a id="sym-652357"></a>

## UGroomAsset::IsSimulationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 811 · prototype

```
UE_API bool UGroomAsset::IsSimulationEnable() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650160)

<a id="sym-652358"></a>

## UGroomAsset::IsDeformationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 812 · prototype

```
UE_API bool UGroomAsset::IsDeformationEnable(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650156)

<a id="sym-652359"></a>

## UGroomAsset::IsGlobalInterpolationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 813 · prototype

```
UE_API bool UGroomAsset::IsGlobalInterpolationEnable(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650159)

<a id="sym-652360"></a>

## UGroomAsset::NeedsInterpolationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 814 · prototype

```
UE_API bool UGroomAsset::NeedsInterpolationData(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650161)

<a id="sym-652361"></a>

## UGroomAsset::NeedsInterpolationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 815 · prototype

```
UE_API bool UGroomAsset::NeedsInterpolationData() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650162)

<a id="sym-652362"></a>

## UGroomAsset::GetGuideType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 816 · prototype

```
EGroomGuideType UGroomAsset::GetGuideType(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650157)

<a id="sym-652363"></a>

## UGroomAsset::UpdateHairGroupsInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 818 · prototype

```
UE_API void UGroomAsset::UpdateHairGroupsInfo()
```

[Разбор связанной реализации](symbols-0651.md#sym-650063)

<a id="sym-652364"></a>

## UGroomAsset::HasGeometryType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 819 · prototype

```
UE_API bool UGroomAsset::HasGeometryType(EGroomGeometryType Type) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650048)

<a id="sym-652365"></a>

## UGroomAsset::HasGeometryType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 820 · prototype

```
UE_API bool UGroomAsset::HasGeometryType(uint32 GroupIndex,EGroomGeometryType Type) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650047)

<a id="sym-652366"></a>

## UGroomAsset::CollectVertexFactoryTypesPerMaterialData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 823 · prototype

```
UE_API TArray<FHairVertexFactoryTypesPerMaterialData> UGroomAsset::CollectVertexFactoryTypesPerMaterialData(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-0651.md#sym-650050)

Комментарий исходника

```
Used for PSO precaching of used materials and vertex factories
```

<a id="sym-652367"></a>

## UGroomAsset::GetAssetPathName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 826 · prototype

```
UE_API FName UGroomAsset::GetAssetPathName(int32 LODIndex=-1)
```

[Разбор связанной реализации](symbols-0651.md#sym-650177)

Комментарий исходника

```
Helper function to return the asset path name, optionally joined with the LOD index if LODIndex > -1.
```

<a id="sym-652368"></a>

## UGroomAsset::GetAssetHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 827 · function

```
uint32 UGroomAsset::GetAssetHash() const
```

AST · строки 827–827

```
827 Возвращает AssetNameHash
```

<a id="sym-652369"></a>

## UGroomAsset::MarkMaterialsHasChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 836 · prototype

```
UE_API void UGroomAsset::MarkMaterialsHasChanged()
```

[Разбор связанной реализации](symbols-0651.md#sym-650081)

<a id="sym-652370"></a>

## UGroomAsset::RecreateResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 838 · prototype

```
UE_API void UGroomAsset::RecreateResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650197)

<a id="sym-652371"></a>

## UGroomAsset::ChangeFeatureLevel

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 840 · prototype

```
UE_API void UGroomAsset::ChangeFeatureLevel(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650199)

<a id="sym-652372"></a>

## UGroomAsset::ChangePlatformLevel

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 842 · prototype

```
UE_API void UGroomAsset::ChangePlatformLevel(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650198)

<a id="sym-652373"></a>

## UGroomAsset::ChangeShaderPlatform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 843 · prototype

```
UE_API void UGroomAsset::ChangeShaderPlatform(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0651.md#sym-650200)

<a id="sym-652374"></a>

## UGroomAsset::GetMaterialIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 851 · prototype

```
UE_API int32 UGroomAsset::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650169)

Комментарий исходника

```
Return the material slot index corresponding to the material name
```

<a id="sym-652375"></a>

## UGroomAsset::IsMaterialSlotNameValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 852 · prototype

```
UE_API bool UGroomAsset::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650170)

<a id="sym-652376"></a>

## UGroomAsset::IsMaterialUsed

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 853 · prototype

```
UE_API bool UGroomAsset::IsMaterialUsed(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650173)

<a id="sym-652377"></a>

## UGroomAsset::GetMaterialSlotNames

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 854 · prototype

```
UE_API TArray<FName> UGroomAsset::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650171)

<a id="sym-652378"></a>

## UGroomAsset::BuildCardsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 856 · prototype

```
UE_API bool UGroomAsset::BuildCardsData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650136)

<a id="sym-652379"></a>

## UGroomAsset::BuildMeshesData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 857 · prototype

```
UE_API bool UGroomAsset::BuildMeshesData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650137)

<a id="sym-652380"></a>

## UGroomAsset::GenerateClassStripFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 868 · prototype

```
UE_API uint8 UGroomAsset::GenerateClassStripFlags(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650032)

<a id="sym-652381"></a>

## UGroomAsset::ValidateSimulationCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 871 · prototype

```
UE_API void UGroomAsset::ValidateSimulationCache()
```

[Разбор связанной реализации](symbols-0651.md#sym-650207)

Комментарий исходника

```
Enable the simulation cache and recompute the cached derived data
```

<a id="sym-652382"></a>

## UGroomAsset::ApplyStripFlags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 874 · prototype

```
void UGroomAsset::ApplyStripFlags(uint8 StripFlags,const class ITargetPlatform * CookTarget)
```

[Разбор связанной реализации](symbols-0651.md#sym-650033)

<a id="sym-652383"></a>

## UGroomAsset::UpdatePhysicsSystems

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 877 · prototype

```
void UGroomAsset::UpdatePhysicsSystems()
```

[Разбор связанной реализации](symbols-0651.md#sym-650085)

Комментарий исходника

```
Update the physics system based on the solver settings enum
```

<a id="sym-652384"></a>

## UGroomAsset::AllocateGuidesResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 880 · prototype

```
FHairStrandsRestResource * UGroomAsset::AllocateGuidesResources(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650142)

Комментарий исходника

```
Functions allocating lazily/on-demand resources (guides, interpolation, RT geometry, ...)
```

<a id="sym-652385"></a>

## UGroomAsset::AllocateInterpolationResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 881 · prototype

```
FHairStrandsInterpolationResource * UGroomAsset::AllocateInterpolationResources(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650143)

<a id="sym-652386"></a>

## UGroomAsset::AllocateCardsRaytracingResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 883 · prototype

```
FHairStrandsRaytracingResource * UGroomAsset::AllocateCardsRaytracingResources(uint32 GroupIndex,uint32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650144)

<a id="sym-652387"></a>

## UGroomAsset::AllocateMeshesRaytracingResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 884 · prototype

```
FHairStrandsRaytracingResource * UGroomAsset::AllocateMeshesRaytracingResources(uint32 GroupIndex,uint32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650145)

<a id="sym-652388"></a>

## UGroomAsset::AllocateStrandsRaytracingResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 885 · prototype

```
FHairStrandsRaytracingResource * UGroomAsset::AllocateStrandsRaytracingResources(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650148)

<a id="sym-652389"></a>

## UGroomAsset::GetStrandsRaytracingResourcesPtr

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 886 · prototype

```
FHairStrandsRaytracingResource ** UGroomAsset::GetStrandsRaytracingResourcesPtr(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650146)

<a id="sym-652390"></a>

## UGroomAsset::HasImportedStrandsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 891 · prototype

```
bool UGroomAsset::HasImportedStrandsData() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650034)

<a id="sym-652391"></a>

## UGroomAsset::BuildHairGroup_Cards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 893 · prototype

```
bool UGroomAsset::BuildHairGroup_Cards(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650135)

<a id="sym-652392"></a>

## UGroomAsset::BuildHairGroup_Meshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 894 · prototype

```
bool UGroomAsset::BuildHairGroup_Meshes(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650139)

<a id="sym-652393"></a>

## UGroomAsset::HasChanged_Cards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 896 · prototype

```
bool UGroomAsset::HasChanged_Cards(uint32 GroupIndex,TArray<bool> & OutIsValid) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650134)

<a id="sym-652394"></a>

## UGroomAsset::HasChanged_Meshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 897 · prototype

```
bool UGroomAsset::HasChanged_Meshes(uint32 GroupIndex,TArray<bool> & OutIsValid) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650138)

<a id="sym-652395"></a>

## UGroomAsset::HasValidData_Cards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 899 · prototype

```
bool UGroomAsset::HasValidData_Cards(uint32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650126)

<a id="sym-652396"></a>

## UGroomAsset::HasValidData_Meshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 900 · prototype

```
bool UGroomAsset::HasValidData_Meshes(uint32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650127)

<a id="sym-652397"></a>

## UGroomAsset::CommitHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 904 · prototype

```
UE_API void UGroomAsset::CommitHairDescription(FHairDescription && HairDescription,EHairDescriptionType Type)
```

[Разбор связанной реализации](symbols-0651.md#sym-650117)

Комментарий исходника

```
Commits a HairDescription to buffer for serialization
```

<a id="sym-652398"></a>

## UGroomAsset::GetHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 907 · prototype

```
UE_API FHairDescription UGroomAsset::GetHairDescription() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650120)

Комментарий исходника

```
Get the current hair description
```

<a id="sym-652399"></a>

## UGroomAsset::LoadHairDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 910 · prototype

```
UE_API FHairDescription UGroomAsset::LoadHairDescription(const EHairDescriptionType DescriptionType) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650119)

Комментарий исходника

```
Loads a specific hair description stored on the asset
```

<a id="sym-652400"></a>

## UGroomAsset::GetHairStrandsDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 913 · prototype

```
UE_API bool UGroomAsset::GetHairStrandsDatas(const int32 GroupIndex,FHairStrandsDatas & OutStrandsData,FHairStrandsDatas & OutGuidesData) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650174)

Комментарий исходника

```
Get/Build render & guides data based on the hair description and interpolation settings
```

<a id="sym-652401"></a>

## UGroomAsset::GetHairCardsGuidesDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 914 · prototype

```
UE_API bool UGroomAsset::GetHairCardsGuidesDatas(const int32 GroupIndex,const int32 LODIndex,FHairStrandsDatas & OutCardsGuidesData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650175)

<a id="sym-652402"></a>

## UGroomAsset::CacheDerivedDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 919 · prototype

```
UE_API bool UGroomAsset::CacheDerivedDatas()
```

[Разбор связанной реализации](symbols-0651.md#sym-650121)

Комментарий исходника

```
Caches the computed (group) groom data with the given build settings from/to the Derived Data Cache, building it if needed.
 This function assumes the interpolation settings are properly populated, as they will be used to build the asset.
```

<a id="sym-652403"></a>

## UGroomAsset::CacheDerivedData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 920 · prototype

```
UE_API bool UGroomAsset::CacheDerivedData(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650122)

<a id="sym-652404"></a>

## UGroomAsset::CacheStrandsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 921 · prototype

```
UE_API bool UGroomAsset::CacheStrandsData(uint32 GroupIndex,FString & OutDerivedDataKey)
```

[Разбор связанной реализации](symbols-0651.md#sym-650123)

<a id="sym-652405"></a>

## UGroomAsset::CacheCardsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 922 · prototype

```
UE_API bool UGroomAsset::CacheCardsData(uint32 GroupIndex,const FString & StrandsKey)
```

[Разбор связанной реализации](symbols-0651.md#sym-650128)

<a id="sym-652406"></a>

## UGroomAsset::CacheMeshesData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 923 · prototype

```
UE_API bool UGroomAsset::CacheMeshesData(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650130)

<a id="sym-652407"></a>

## UGroomAsset::GetDerivedDataKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 925 · prototype

```
UE_API FString UGroomAsset::GetDerivedDataKey(bool bUseCacheKey=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650113)

<a id="sym-652408"></a>

## UGroomAsset::GetDerivedDataKeyForCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 926 · prototype

```
UE_API FString UGroomAsset::GetDerivedDataKeyForCards(uint32 GroupIt,const FString & StrandsKey)
```

[Разбор связанной реализации](symbols-0651.md#sym-650114)

<a id="sym-652409"></a>

## UGroomAsset::GetDerivedDataKeyForStrands

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 927 · prototype

```
UE_API FString UGroomAsset::GetDerivedDataKeyForStrands(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650116)

<a id="sym-652410"></a>

## UGroomAsset::GetDerivedDataKeyForMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 928 · prototype

```
UE_API FString UGroomAsset::GetDerivedDataKeyForMeshes(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650115)

<a id="sym-652411"></a>

## UGroomAsset::GetHairDescriptionGroups

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 930 · prototype

```
UE_API const FHairDescriptionGroups & UGroomAsset::GetHairDescriptionGroups() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650118)

<a id="sym-652412"></a>

## UGroomAsset::SetHairDescriptionType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 934 · function

```
void UGroomAsset::SetHairDescriptionType(const EHairDescriptionType DescriptionType)
```

Выполняет присваивание HairDescriptionType из DescriptionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 934–934

```
934 Записывает в HairDescriptionType значение DescriptionType
```

<a id="sym-652413"></a>

## UGroomAsset::GetHairDescriptionType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 937 · function

```
EHairDescriptionType UGroomAsset::GetHairDescriptionType() const
```

AST · строки 937–937

```
937 Возвращает HairDescriptionType
```

<a id="sym-652414"></a>

## UGroomAsset::GetHairDescriptionIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 940 · function

```
uint8 UGroomAsset::GetHairDescriptionIndex() const
```

AST · строки 940–940

```
940 Возвращает FMath::Clamp(static_cast<uint8>(HairDescriptionType),0, 1)
```

<a id="sym-652415"></a>

## UGroomAsset::IsFullyCached

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 942 · prototype

```
bool UGroomAsset::IsFullyCached()
```

[Разбор связанной реализации](symbols-0651.md#sym-650112)

<a id="sym-652416"></a>

## UGroomAsset::UpdateCachedSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 967 · prototype

```
UE_API void UGroomAsset::UpdateCachedSettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650140)

<a id="sym-652417"></a>

## UGroomAsset::SavePendingProceduralAssets

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 969 · prototype

```
void UGroomAsset::SavePendingProceduralAssets()
```

Реализация для этой записи пока не установлена.

<a id="sym-652418"></a>

## FGroomAssetMemoryStats::Get

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 1009 · prototype

```
FGroomAssetMemoryStats FGroomAssetMemoryStats::Get(const FHairGroupPlatformData & InData,const FHairGroupResources & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650014)

<a id="sym-652419"></a>

## FGroomAssetMemoryStats::Accumulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 1010 · prototype

```
void FGroomAssetMemoryStats::Accumulate(const FGroomAssetMemoryStats & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650015)

<a id="sym-652420"></a>

## FGroomAssetMemoryStats::GetTotalCPUSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 1011 · prototype

```
uint32 FGroomAssetMemoryStats::GetTotalCPUSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650016)

<a id="sym-652421"></a>

## FGroomAssetMemoryStats::GetTotalGPUSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAsset.h, строка 1012 · prototype

```
uint32 FGroomAssetMemoryStats::GetTotalGPUSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650017)

<a id="sym-652422"></a>

## GetHairTextureLayoutTextureCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 43 · prototype

```
uint32 GetHairTextureLayoutTextureCount(EHairTextureLayout In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650216)

Комментарий исходника

```
Returns the number of textures used for a particular layout
```

<a id="sym-652423"></a>

## GetHairTextureLayoutTextureName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 44 · prototype

```
const TCHAR * GetHairTextureLayoutTextureName(EHairTextureLayout InLayout,uint32 InIndex,bool bDetail)
```

[Разбор связанной реализации](symbols-0651.md#sym-650217)

<a id="sym-652424"></a>

## FHairGroupCardsTextures::SetLayout

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 87 · prototype

```
UE_API void FHairGroupCardsTextures::SetLayout(EHairTextureLayout InLayout)
```

[Разбор связанной реализации](symbols-0651.md#sym-650209)

<a id="sym-652425"></a>

## FHairGroupCardsTextures::SetTexture

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 88 · prototype

```
UE_API void FHairGroupCardsTextures::SetTexture(int32 SlotID,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0651.md#sym-650210)

<a id="sym-652426"></a>

## UHairCardGenerationSettings::BuildDDCKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 103 · prototype

```
void UHairCardGenerationSettings::BuildDDCKey(FArchive & Ar)
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-652427"></a>

## FHairGroupsCardsSourceDescription::FHairGroupsCardsSourceDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 111 · prototype

```
UE_API FHairGroupsCardsSourceDescription::FHairGroupsCardsSourceDescription()
```

[Разбор связанной реализации](symbols-0651.md#sym-650208)

<a id="sym-652428"></a>

## FHairGroupsCardsSourceDescription::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 158 · prototype

```
UE_API bool FHairGroupsCardsSourceDescription::operator ==(const FHairGroupsCardsSourceDescription & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650211)

<a id="sym-652429"></a>

## FHairGroupsCardsSourceDescription::GetMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 160 · prototype

```
UE_API UStaticMesh * FHairGroupsCardsSourceDescription::GetMesh() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650215)

<a id="sym-652430"></a>

## FHairGroupsCardsSourceDescription::GetMeshKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 161 · prototype

```
UE_API FString FHairGroupsCardsSourceDescription::GetMeshKey() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650212)

<a id="sym-652431"></a>

## FHairGroupsCardsSourceDescription::HasMeshChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 162 · prototype

```
UE_API bool FHairGroupsCardsSourceDescription::HasMeshChanged() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650213)

<a id="sym-652432"></a>

## FHairGroupsCardsSourceDescription::UpdateMeshKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetCards.h, строка 163 · prototype

```
UE_API void FHairGroupsCardsSourceDescription::UpdateMeshKey()
```

[Разбор связанной реализации](symbols-0651.md#sym-650214)

<a id="sym-652433"></a>

## UDataflowGroomContent::UDataflowGroomContent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 25 · prototype

```
UE_API UDataflowGroomContent::UDataflowGroomContent()
```

[Разбор связанной реализации](symbols-0651.md#sym-650218)

<a id="sym-652434"></a>

## UDataflowGroomContent::~UDataflowGroomContent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 26 · prototype

```
UDataflowGroomContent::~UDataflowGroomContent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652435"></a>

## UDataflowGroomContent::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 29 · prototype

```
UE_API void UDataflowGroomContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650220)

<a id="sym-652436"></a>

## UDataflowGroomContent::SetBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 33 · prototype

```
UE_API void UDataflowGroomContent::SetBindingAsset(const TObjectPtr<UGroomBindingAsset> & InBindingAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650219)

Комментарий исходника

```
Data flow binding asset accessors
```

<a id="sym-652437"></a>

## UDataflowGroomContent::GetBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 34 · function

```
const TObjectPtr<UGroomBindingAsset> & UDataflowGroomContent::GetBindingAsset() const
```

Границы Ctags · строки 34–34

```
34 Возвращает BindingAsset
```

<a id="sym-652438"></a>

## UDataflowGroomContent::AddReferencedObjects

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 37 · prototype

```
UE_API void UDataflowGroomContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0651.md#sym-650221)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-652439"></a>

## UDataflowGroomContent::SetActorProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 40 · prototype

```
UE_API void UDataflowGroomContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650222)

Комментарий исходника

```
Set all the preview actor exposed properties
```

<a id="sym-652440"></a>

## FGroomDataflowSettings::FGroomDataflowSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 54 · prototype

```
UE_API FGroomDataflowSettings::FGroomDataflowSettings(UObject * InOwner=nullptr,UDataflow * InDataflowAsset=nullptr,FName InTerminalNodeName=NAME_None)
```

[Разбор связанной реализации](symbols-0651.md#sym-650227)

<a id="sym-652441"></a>

## FGroomDataflowSettings::GetDataflowAssetMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 57 · prototype

```
UE_API FName FGroomDataflowSettings::GetDataflowAssetMemberName()
```

[Разбор связанной реализации](symbols-0651.md#sym-650228)

Комментарий исходника

```
Return the Dataflow asset name.
```

<a id="sym-652442"></a>

## FGroomDataflowSettings::GetDataflowTerminalMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 60 · prototype

```
UE_API FName FGroomDataflowSettings::GetDataflowTerminalMemberName()
```

[Разбор связанной реализации](symbols-0651.md#sym-650229)

Комментарий исходника

```
Return the Dataflow terminal name.
```

<a id="sym-652443"></a>

## FGroomDataflowSettings::GetSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 63 · function

```
USkeletalMesh * FGroomDataflowSettings::GetSkeletalMesh(const int32 GroupIndex) const
```

AST · строки 63–63

```
63 Возвращает !SkeletalMeshes.IsValidIndex(GroupIndex) ? nullptr : SkeletalMeshes[GroupIndex]
```

<a id="sym-652444"></a>

## FGroomDataflowSettings::GetMeshLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 66 · function

```
int32 FGroomDataflowSettings::GetMeshLOD(const int32 GroupIndex) const
```

AST · строки 66–66

```
66 Возвращает !MeshLODs.IsValidIndex(GroupIndex) ? INDEX_NONE : MeshLODs[GroupIndex]
```

<a id="sym-652445"></a>

## FGroomDataflowSettings::GetRestCollection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 69 · function

```
const FManagedArrayCollection * FGroomDataflowSettings::GetRestCollection() const
```

Возвращает результат RestCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает RestCollection.Get()
```

<a id="sym-652446"></a>

## FGroomDataflowSettings::InitSkeletalMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 72 · function

```
void FGroomDataflowSettings::InitSkeletalMeshes(const int32 NumGroups)
```

AST · строки 72–72

```
72 Вызывает SkeletalMeshes.Init(nullptr, NumGroups)
72 Вызывает MeshLODs.Init(INDEX_NONE, NumGroups)
```

<a id="sym-652447"></a>

## FGroomDataflowSettings::SetSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 75 · function

```
void FGroomDataflowSettings::SetSkeletalMesh(const int32 GroupIndex,USkeletalMesh * SkeletalMesh,const int32 MeshLOD)
```

AST · строки 75–82

```
77 Если (SkeletalMeshes.IsValidIndex(GroupIndex) && MeshLODs.IsValidIndex(GroupIndex))
79   Записывает в SkeletalMeshes[GroupIndex] значение SkeletalMesh
80   Записывает в MeshLODs[GroupIndex] значение MeshLOD
```

<a id="sym-652448"></a>

## FGroomDataflowSettings::SetRestCollection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 85 · function

```
void FGroomDataflowSettings::SetRestCollection(FManagedArrayCollection * InRestCollection)
```

AST · строки 85–85

```
85 Записывает в RestCollection значение TSharedPtr<FManagedArrayCollection, ESPMode::ThreadSafe>(InRestCollection)
```

<a id="sym-652449"></a>

## FGroomDataflowSettings::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 88 · prototype

```
UE_API bool FGroomDataflowSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650230)

Комментарий исходника

```
Custom serialization function for the ManagedArrayCollection
```

<a id="sym-652450"></a>

## FGroomDataflowSettings::SetPreviewBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 93 · prototype

```
UE_API void FGroomDataflowSettings::SetPreviewBindingAsset(UGroomBindingAsset * BindingAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650223)

Комментарий исходника

```
Preview scene binding asset setter
```

<a id="sym-652451"></a>

## FGroomDataflowSettings::GetPreviewBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 96 · prototype

```
UE_API UGroomBindingAsset * FGroomDataflowSettings::GetPreviewBindingAsset() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650224)

Комментарий исходника

```
Preview scene binding asset setter
```

<a id="sym-652452"></a>

## FGroomDataflowSettings::SetPreviewAnimationAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 99 · prototype

```
UE_API void FGroomDataflowSettings::SetPreviewAnimationAsset(UAnimationAsset * AnimationAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650225)

Комментарий исходника

```
Preview scene animation setter
```

<a id="sym-652453"></a>

## FGroomDataflowSettings::GetPreviewAnimationAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetDataflow.h, строка 102 · prototype

```
UE_API UAnimationAsset * FGroomDataflowSettings::GetPreviewAnimationAsset() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650226)

Комментарий исходника

```
Preview scene animation getter
```

<a id="sym-652454"></a>

## FHairLODSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 112 · prototype

```
UE_API bool FHairLODSettings::operator ==(const FHairLODSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650236)

<a id="sym-652455"></a>

## FHairDecimationSettings::FHairDecimationSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 120 · prototype

```
UE_API FHairDecimationSettings::FHairDecimationSettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650232)

<a id="sym-652456"></a>

## FHairDecimationSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 130 · prototype

```
UE_API bool FHairDecimationSettings::operator ==(const FHairDecimationSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650238)

<a id="sym-652457"></a>

## FHairInterpolationSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 136 · prototype

```
FHairInterpolationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652458"></a>

## FHairInterpolationSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 176 · prototype

```
UE_API bool FHairInterpolationSettings::operator ==(const FHairInterpolationSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650239)

<a id="sym-652459"></a>

## FHairDeformationSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 182 · prototype

```
FHairDeformationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652460"></a>

## FHairDeformationSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 195 · prototype

```
UE_API bool FHairDeformationSettings::operator ==(const FHairDeformationSettings & A) const
```

Реализация для этой записи пока не установлена.

<a id="sym-652461"></a>

## FHairGroupsInterpolation::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 201 · prototype

```
FHairGroupsInterpolation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652462"></a>

## FHairGroupsInterpolation::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 221 · prototype

```
UE_API bool FHairGroupsInterpolation::operator ==(const FHairGroupsInterpolation & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650240)

<a id="sym-652463"></a>

## FHairGroupsInterpolation::BuildDDCKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 223 · prototype

```
UE_API void FHairGroupsInterpolation::BuildDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650241)

<a id="sym-652464"></a>

## FHairGroupsLOD::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 229 · prototype

```
FHairGroupsLOD::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652465"></a>

## FHairGroupsLOD::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 238 · prototype

```
UE_API bool FHairGroupsLOD::operator ==(const FHairGroupsLOD & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650237)

<a id="sym-652466"></a>

## FHairGroupsLOD::BuildDDCKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 240 · prototype

```
UE_API void FHairGroupsLOD::BuildDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650242)

<a id="sym-652467"></a>

## FHairGroupsLOD::GetDefault

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetInterpolation.h, строка 241 · prototype

```
UE_API FHairGroupsLOD FHairGroupsLOD::GetDefault()
```

[Разбор связанной реализации](symbols-0651.md#sym-650243)

<a id="sym-652468"></a>

## FHairGroupsMeshesSourceDescription::FHairGroupsMeshesSourceDescription

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetMeshes.h, строка 23 · prototype

```
UE_API FHairGroupsMeshesSourceDescription::FHairGroupsMeshesSourceDescription()
```

[Разбор связанной реализации](symbols-0651.md#sym-650244)

<a id="sym-652469"></a>

## FHairGroupsMeshesSourceDescription::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetMeshes.h, строка 49 · prototype

```
UE_API bool FHairGroupsMeshesSourceDescription::operator ==(const FHairGroupsMeshesSourceDescription & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650245)

<a id="sym-652470"></a>

## FHairGroupsMeshesSourceDescription::GetMeshKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetMeshes.h, строка 51 · prototype

```
UE_API FString FHairGroupsMeshesSourceDescription::GetMeshKey() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650246)

<a id="sym-652471"></a>

## FHairGroupsMeshesSourceDescription::HasMeshChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetMeshes.h, строка 52 · prototype

```
UE_API bool FHairGroupsMeshesSourceDescription::HasMeshChanged() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650247)

<a id="sym-652472"></a>

## FHairGroupsMeshesSourceDescription::UpdateMeshKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetMeshes.h, строка 53 · prototype

```
UE_API void FHairGroupsMeshesSourceDescription::UpdateMeshKey()
```

[Разбор связанной реализации](symbols-0651.md#sym-650248)

<a id="sym-652473"></a>

## FHairSolverSettings::FHairSolverSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 51 · prototype

```
UE_API FHairSolverSettings::FHairSolverSettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650249)

<a id="sym-652474"></a>

## FHairSolverSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 85 · prototype

```
UE_API bool FHairSolverSettings::operator ==(const FHairSolverSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650258)

<a id="sym-652475"></a>

## FHairExternalForces::FHairExternalForces

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 93 · prototype

```
UE_API FHairExternalForces::FHairExternalForces()
```

[Разбор связанной реализации](symbols-0651.md#sym-650250)

<a id="sym-652476"></a>

## FHairExternalForces::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 107 · prototype

```
UE_API bool FHairExternalForces::operator ==(const FHairExternalForces & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650259)

<a id="sym-652477"></a>

## FHairBendConstraint::FHairBendConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 115 · prototype

```
UE_API FHairBendConstraint::FHairBendConstraint()
```

[Разбор связанной реализации](symbols-0651.md#sym-650251)

<a id="sym-652478"></a>

## FHairBendConstraint::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 137 · prototype

```
UE_API bool FHairBendConstraint::operator ==(const FHairBendConstraint & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650260)

<a id="sym-652479"></a>

## FHairStretchConstraint::FHairStretchConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 146 · prototype

```
UE_API FHairStretchConstraint::FHairStretchConstraint()
```

[Разбор связанной реализации](symbols-0651.md#sym-650252)

<a id="sym-652480"></a>

## FHairStretchConstraint::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 168 · prototype

```
UE_API bool FHairStretchConstraint::operator ==(const FHairStretchConstraint & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650261)

<a id="sym-652481"></a>

## FHairCollisionConstraint::FHairCollisionConstraint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 176 · prototype

```
UE_API FHairCollisionConstraint::FHairCollisionConstraint()
```

[Разбор связанной реализации](symbols-0651.md#sym-650253)

<a id="sym-652482"></a>

## FHairCollisionConstraint::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 210 · prototype

```
UE_API bool FHairCollisionConstraint::operator ==(const FHairCollisionConstraint & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650262)

<a id="sym-652483"></a>

## FHairMaterialConstraints::FHairMaterialConstraints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 219 · prototype

```
UE_API FHairMaterialConstraints::FHairMaterialConstraints()
```

[Разбор связанной реализации](symbols-0651.md#sym-650254)

<a id="sym-652484"></a>

## FHairMaterialConstraints::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 233 · prototype

```
UE_API bool FHairMaterialConstraints::operator ==(const FHairMaterialConstraints & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650263)

<a id="sym-652485"></a>

## FHairStrandsParameters::FHairStrandsParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 241 · prototype

```
UE_API FHairStrandsParameters::FHairStrandsParameters()
```

[Разбор связанной реализации](symbols-0651.md#sym-650255)

<a id="sym-652486"></a>

## FHairStrandsParameters::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 263 · prototype

```
UE_API bool FHairStrandsParameters::operator ==(const FHairStrandsParameters & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650264)

<a id="sym-652487"></a>

## FHairGroupsPhysics::FHairGroupsPhysics

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 271 · prototype

```
UE_API FHairGroupsPhysics::FHairGroupsPhysics()
```

[Разбор связанной реализации](symbols-0651.md#sym-650256)

<a id="sym-652488"></a>

## FHairGroupsPhysics::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 295 · prototype

```
UE_API bool FHairGroupsPhysics::operator ==(const FHairGroupsPhysics & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650265)

<a id="sym-652489"></a>

## FHairGroupsPhysics::BuildDDCKey

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 298 · prototype

```
void FHairGroupsPhysics::BuildDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650257)

Комментарий исходника

```
Build DDC key
```

<a id="sym-652490"></a>

## FHairSimulationSolver::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 304 · prototype

```
FHairSimulationSolver::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652491"></a>

## FHairSimulationForces::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 314 · prototype

```
FHairSimulationForces::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652492"></a>

## FHairSimulationConstraints::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 332 · prototype

```
FHairSimulationConstraints::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652493"></a>

## FHairSimulationSetup::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 370 · prototype

```
FHairSimulationSetup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652494"></a>

## FHairSimulationSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetPhysics.h, строка 404 · prototype

```
FHairSimulationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652495"></a>

## FHairGeometrySettings::FHairGeometrySettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 21 · prototype

```
UE_API FHairGeometrySettings::FHairGeometrySettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650266)

<a id="sym-652496"></a>

## FHairGeometrySettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 37 · prototype

```
UE_API bool FHairGeometrySettings::operator ==(const FHairGeometrySettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650270)

<a id="sym-652497"></a>

## FHairShadowSettings::FHairShadowSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 45 · prototype

```
UE_API FHairShadowSettings::FHairShadowSettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650267)

<a id="sym-652498"></a>

## FHairShadowSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 63 · prototype

```
UE_API bool FHairShadowSettings::operator ==(const FHairShadowSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650271)

<a id="sym-652499"></a>

## FHairAdvancedRenderingSettings::FHairAdvancedRenderingSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 71 · prototype

```
UE_API FHairAdvancedRenderingSettings::FHairAdvancedRenderingSettings()
```

[Разбор связанной реализации](symbols-0651.md#sym-650268)

<a id="sym-652500"></a>

## FHairAdvancedRenderingSettings::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 81 · prototype

```
UE_API bool FHairAdvancedRenderingSettings::operator ==(const FHairAdvancedRenderingSettings & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650272)

<a id="sym-652501"></a>

## FHairGroupsRendering::FHairGroupsRendering

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 89 · prototype

```
UE_API FHairGroupsRendering::FHairGroupsRendering()
```

[Разбор связанной реализации](symbols-0651.md#sym-650269)

<a id="sym-652502"></a>

## FHairGroupsRendering::operator ==

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomAssetRendering.h, строка 113 · prototype

```
UE_API bool FHairGroupsRendering::operator ==(const FHairGroupsRendering & A) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650273)

<a id="sym-652503"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 80 · prototype

```
ENUM_CLASS_FLAGS(EGroomBindingAsyncProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-652504"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 90 · prototype

```
ENUM_CLASS_FLAGS(EGroomBindingAsyncPropertyLockType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-652505"></a>

## FGroomBindingAsyncBuildScope::FGroomBindingAsyncBuildScope

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 96 · prototype

```
FGroomBindingAsyncBuildScope::FGroomBindingAsyncBuildScope(const UGroomBindingAsset * Asset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650282)

<a id="sym-652506"></a>

## FGroomBindingAsyncBuildScope::~FGroomBindingAsyncBuildScope

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 97 · prototype

```
FGroomBindingAsyncBuildScope::~FGroomBindingAsyncBuildScope()
```

[Разбор связанной реализации](symbols-0651.md#sym-650283)

<a id="sym-652507"></a>

## FGroomBindingAsyncBuildScope::ShouldWaitOnLockedProperties

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 98 · prototype

```
bool FGroomBindingAsyncBuildScope::ShouldWaitOnLockedProperties(const UGroomBindingAsset * Asset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650284)

<a id="sym-652508"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 113 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnGroomBindingAssetBuildComplete,UGroomBindingAsset *,GroomBinding,EGroomBindingAssetBuildResult,Result)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGroomBindingAssetBuildComplete,UGroomBindingAsset *,GroomBinding,EGroomBindingAssetBuildResult,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-652509"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 114 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGroomBindingAssetBuildCompleteNative,UGroomBindingAsset *,EGroomBindingAssetBuildResult)
```

Явное объявление · строки 114–114

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGroomBindingAssetBuildCompleteNative,UGroomBindingAsset *,EGroomBindingAssetBuildResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-652510"></a>

## FGroomBindingBuildContext::FGroomBindingBuildContext

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 118 · prototype

```
FGroomBindingBuildContext::FGroomBindingBuildContext()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652511"></a>

## FGroomBindingBuildContext::FGroomBindingBuildContext

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 120 · prototype

```
FGroomBindingBuildContext::FGroomBindingBuildContext(const FGroomBindingBuildContext &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-652512"></a>

## FGroomBindingBuildContext::operator =

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 121 · prototype

```
FGroomBindingBuildContext & FGroomBindingBuildContext::operator =(const FGroomBindingBuildContext &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-652513"></a>

## FGroomBindingBuildContext::FGroomBindingBuildContext

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 123 · prototype

```
FGroomBindingBuildContext::FGroomBindingBuildContext(FGroomBindingBuildContext &&)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652514"></a>

## FGroomBindingBuildContext::operator =

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 124 · prototype

```
FGroomBindingBuildContext & FGroomBindingBuildContext::operator =(FGroomBindingBuildContext &&)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-652515"></a>

## FGroomBindingAsyncBuildWorker::FGroomBindingAsyncBuildWorker

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 148 · function

```
FGroomBindingAsyncBuildWorker::FGroomBindingAsyncBuildWorker(UGroomBindingAsset * InGroomBinding,FGroomBindingBuildContext && InBuildContext)
```

AST · строки 148–154

```
151 Инициализирует — : GroomBinding(InGroomBinding) , BuildContext(MoveTemp(InBuildContext))
153 Пустое тело функции.
```

<a id="sym-652516"></a>

## FGroomBindingAsyncBuildWorker::GetStatId

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 156 · function

```
TStatId FGroomBindingAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGroomBindingAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGroomBindingAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-652517"></a>

## FGroomBindingAsyncBuildWorker::DoWork

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 161 · prototype

```
void FGroomBindingAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-0651.md#sym-650285)

<a id="sym-652518"></a>

## FGroomBindingAsyncBuildTask::FGroomBindingAsyncBuildTask

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 166 · function

```
FGroomBindingAsyncBuildTask::FGroomBindingAsyncBuildTask(UGroomBindingAsset * InGroomBinding,FGroomBindingBuildContext && InBuildContext)
```

AST · строки 166–172

```
169 Инициализирует — : FAsyncTask<FGroomBindingAsyncBuildWorker>(InGroomBinding, MoveTemp(InBuildContext)) , GroomBinding(InGroomBinding)
171 Пустое тело функции.
```

<a id="sym-652519"></a>

## UGroomBindingAsset::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 187 · prototype

```
UGroomBindingAsset::DECLARE_MULTICAST_DELEGATE(FOnGroomBindingAssetChanged)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroomBindingAssetChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-652520"></a>

## UGroomBindingAsset::GetGroomBindingTypeMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 197 · prototype

```
UE_API FName UGroomBindingAsset::GetGroomBindingTypeMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652521"></a>

## UGroomBindingAsset::GetGroomBindingType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 198 · prototype

```
UE_API EGroomBindingMeshType UGroomBindingAsset::GetGroomBindingType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652522"></a>

## UGroomBindingAsset::SetGroomBindingType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 199 · prototype

```
UE_API void UGroomBindingAsset::SetGroomBindingType(EGroomBindingMeshType InGroomBindingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-652523"></a>

## UGroomBindingAsset::GetGroomMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 208 · prototype

```
UE_API FName UGroomBindingAsset::GetGroomMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652524"></a>

## UGroomBindingAsset::GetGroom

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 209 · prototype

```
UE_API UGroomAsset * UGroomBindingAsset::GetGroom() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1795](symbols-0651.md#sym-650344) · [строка 1804](symbols-0651.md#sym-650345)

<a id="sym-652525"></a>

## UGroomBindingAsset::SetGroom

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 210 · prototype

```
UE_API void UGroomBindingAsset::SetGroom(UGroomAsset * InGroom)
```

[Разбор связанной реализации](symbols-0651.md#sym-650348)

<a id="sym-652526"></a>

## UGroomBindingAsset::GetSourceSkeletalMeshMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 220 · prototype

```
UE_API FName UGroomBindingAsset::GetSourceSkeletalMeshMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652527"></a>

## UGroomBindingAsset::GetSourceSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 221 · prototype

```
UE_API USkeletalMesh * UGroomBindingAsset::GetSourceSkeletalMesh() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 590](symbols-0651.md#sym-650301) · [строка 1818](symbols-0651.md#sym-650346) · [строка 1832](symbols-0651.md#sym-650347)

<a id="sym-652528"></a>

## UGroomBindingAsset::SetSourceSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 222 · prototype

```
UE_API void UGroomBindingAsset::SetSourceSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0651.md#sym-650349)

<a id="sym-652529"></a>

## UGroomBindingAsset::GetSourceMeshRequestedLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 230 · prototype

```
UE_API FName UGroomBindingAsset::GetSourceMeshRequestedLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652530"></a>

## UGroomBindingAsset::GetSourceMeshRequestedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 231 · prototype

```
UE_API int32 UGroomBindingAsset::GetSourceMeshRequestedLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652531"></a>

## UGroomBindingAsset::SetSourceMeshRequestedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 232 · prototype

```
UE_API void UGroomBindingAsset::SetSourceMeshRequestedLOD(int32 InSourceMeshRequestedLOD)
```

Реализация для этой записи пока не установлена.

<a id="sym-652532"></a>

## UGroomBindingAsset::SetSourceMeshUsedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 239 · prototype

```
UE_API void UGroomBindingAsset::SetSourceMeshUsedLOD(int32 InSourceMeshUsedLOD)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1504](symbols-0651.md#sym-650330)

<a id="sym-652533"></a>

## UGroomBindingAsset::GetSourceMeshUsedLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 241 · prototype

```
UE_API FName UGroomBindingAsset::GetSourceMeshUsedLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652534"></a>

## UGroomBindingAsset::GetSourceMeshUsedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 242 · prototype

```
UE_API int32 UGroomBindingAsset::GetSourceMeshUsedLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652535"></a>

## UGroomBindingAsset::GetTargetSkeletalMeshMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 251 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetSkeletalMeshMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652536"></a>

## UGroomBindingAsset::GetTargetSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 252 · prototype

```
UE_API USkeletalMesh * UGroomBindingAsset::GetTargetSkeletalMesh() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 585](symbols-0651.md#sym-650301) · [строка 1813](symbols-0651.md#sym-650346) · [строка 1826](symbols-0651.md#sym-650347)

<a id="sym-652537"></a>

## UGroomBindingAsset::SetTargetSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 253 · prototype

```
UE_API void UGroomBindingAsset::SetTargetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0651.md#sym-650350)

<a id="sym-652538"></a>

## UGroomBindingAsset::GetTargetMeshRequestedMinLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 261 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetMeshRequestedMinLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652539"></a>

## UGroomBindingAsset::GetTargetMeshRequestedMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 262 · prototype

```
UE_API int32 UGroomBindingAsset::GetTargetMeshRequestedMinLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652540"></a>

## UGroomBindingAsset::SetTargetMeshRequestedMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 263 · prototype

```
UE_API void UGroomBindingAsset::SetTargetMeshRequestedMinLOD(int32 InTargetMeshRequestedMinLOD)
```

Реализация для этой записи пока не установлена.

<a id="sym-652541"></a>

## UGroomBindingAsset::SetTargetMeshUsedMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 270 · prototype

```
UE_API void UGroomBindingAsset::SetTargetMeshUsedMinLOD(int32 InTargetMeshUsedMinLOD)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1505](symbols-0651.md#sym-650330)

<a id="sym-652542"></a>

## UGroomBindingAsset::GetTargetMeshUsedMinLODMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 272 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetMeshUsedMinLODMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652543"></a>

## UGroomBindingAsset::GetTargetMeshUsedMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 273 · prototype

```
UE_API int32 UGroomBindingAsset::GetTargetMeshUsedMinLOD() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652544"></a>

## UGroomBindingAsset::GetSourceGeometryCacheMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 281 · prototype

```
UE_API FName UGroomBindingAsset::GetSourceGeometryCacheMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652545"></a>

## UGroomBindingAsset::GetSourceGeometryCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 282 · prototype

```
UE_API UGeometryCache * UGroomBindingAsset::GetSourceGeometryCache() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 600](symbols-0651.md#sym-650301)

<a id="sym-652546"></a>

## UGroomBindingAsset::SetSourceGeometryCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 283 · prototype

```
UE_API void UGroomBindingAsset::SetSourceGeometryCache(UGeometryCache * InGeometryCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-652547"></a>

## UGroomBindingAsset::GetTargetGeometryCacheMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 291 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetGeometryCacheMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652548"></a>

## UGroomBindingAsset::GetTargetGeometryCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 292 · prototype

```
UE_API UGeometryCache * UGroomBindingAsset::GetTargetGeometryCache() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 595](symbols-0651.md#sym-650301)

<a id="sym-652549"></a>

## UGroomBindingAsset::SetTargetGeometryCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 293 · prototype

```
UE_API void UGroomBindingAsset::SetTargetGeometryCache(UGeometryCache * InGeometryCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-652550"></a>

## UGroomBindingAsset::GetNumInterpolationPointsMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 302 · prototype

```
UE_API FName UGroomBindingAsset::GetNumInterpolationPointsMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652551"></a>

## UGroomBindingAsset::GetNumInterpolationPoints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 303 · prototype

```
UE_API int32 UGroomBindingAsset::GetNumInterpolationPoints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652552"></a>

## UGroomBindingAsset::SetNumInterpolationPoints

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 304 · prototype

```
UE_API void UGroomBindingAsset::SetNumInterpolationPoints(int32 InNumInterpolationPoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-652553"></a>

## UGroomBindingAsset::GetMatchingSectionMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 313 · prototype

```
UE_API FName UGroomBindingAsset::GetMatchingSectionMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652554"></a>

## UGroomBindingAsset::GetMatchingSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 314 · prototype

```
UE_API int32 UGroomBindingAsset::GetMatchingSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652555"></a>

## UGroomBindingAsset::SetMatchingSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 315 · prototype

```
UE_API void UGroomBindingAsset::SetMatchingSection(int32 InMatchingSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-652556"></a>

## UGroomBindingAsset::GetTargetBindingAttributeMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 324 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetBindingAttributeMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652557"></a>

## UGroomBindingAsset::GetTargetBindingAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 325 · prototype

```
UE_API FName UGroomBindingAsset::GetTargetBindingAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-652558"></a>

## UGroomBindingAsset::SetTargetBindingAttribute

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 326 · prototype

```
UE_API void UGroomBindingAsset::SetTargetBindingAttribute(FName InAttributeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-652559"></a>

## UGroomBindingAsset::GetGroupInfosMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 334 · prototype

```
UE_API FName UGroomBindingAsset::GetGroupInfosMemberName()
```

Реализация для этой записи пока не установлена.

<a id="sym-652560"></a>

## UGroomBindingAsset::GetGroupInfos

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 335 · prototype

```
UE_API const TArray<FGoomBindingGroupInfo> & UGroomBindingAsset::GetGroupInfos() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1286](symbols-0651.md#sym-650326)

<a id="sym-652561"></a>

## UGroomBindingAsset::SetGroupInfos

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 336 · prototype

```
UE_API void UGroomBindingAsset::SetGroupInfos(const TArray<FGoomBindingGroupInfo> & InGroupInfos)
```

Реализация для этой записи пока не установлена.

<a id="sym-652562"></a>

## UGroomBindingAsset::GetGroupInfos

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 337 · prototype

```
UE_API TArray<FGoomBindingGroupInfo> & UGroomBindingAsset::GetGroupInfos()
```

[Разбор связанной реализации](symbols-0651.md#sym-650351)

<a id="sym-652563"></a>

## UGroomBindingAsset::GetHairGroupResourcesMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 353 · prototype

```
UE_API FName UGroomBindingAsset::GetHairGroupResourcesMemberName()
```

[Разбор связанной реализации](symbols-0651.md#sym-650354)

<a id="sym-652564"></a>

## UGroomBindingAsset::GetHairGroupResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 354 · prototype

```
UE_API FHairGroupResources & UGroomBindingAsset::GetHairGroupResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650355)

<a id="sym-652565"></a>

## UGroomBindingAsset::GetHairGroupResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 355 · prototype

```
UE_API const FHairGroupResources & UGroomBindingAsset::GetHairGroupResources() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 426](symbols-0651.md#sym-650290)

<a id="sym-652566"></a>

## UGroomBindingAsset::SetHairGroupResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 356 · prototype

```
UE_API void UGroomBindingAsset::SetHairGroupResources(FHairGroupResources InHairGroupResources)
```

Реализация для этой записи пока не установлена.

<a id="sym-652567"></a>

## UGroomBindingAsset::AddHairGroupResourcesToDelete

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 388 · prototype

```
UE_API void UGroomBindingAsset::AddHairGroupResourcesToDelete(FHairGroupResource & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650352)

<a id="sym-652568"></a>

## UGroomBindingAsset::RemoveHairGroupResourcesToDelete

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 389 · prototype

```
UE_API bool UGroomBindingAsset::RemoveHairGroupResourcesToDelete(FHairGroupResource & Out)
```

[Разбор связанной реализации](symbols-0651.md#sym-650353)

<a id="sym-652569"></a>

## UGroomBindingAsset::GetHairGroupPlatformDataMemberName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 391 · prototype

```
UE_API FName UGroomBindingAsset::GetHairGroupPlatformDataMemberName()
```

[Разбор связанной реализации](symbols-0651.md#sym-650358)

<a id="sym-652570"></a>

## UGroomBindingAsset::GetHairGroupsPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 392 · prototype

```
UE_API const TArray<FHairGroupPlatformData> & UGroomBindingAsset::GetHairGroupsPlatformData() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1285](symbols-0651.md#sym-650326)

<a id="sym-652571"></a>

## UGroomBindingAsset::GetHairGroupsPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 393 · prototype

```
UE_API TArray<FHairGroupPlatformData> & UGroomBindingAsset::GetHairGroupsPlatformData()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1285](symbols-0651.md#sym-650326)

<a id="sym-652572"></a>

## UGroomBindingAsset::GetResourceSizeEx

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 397 · prototype

```
UE_API void UGroomBindingAsset::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0651.md#sym-650339)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-652573"></a>

## UGroomBindingAsset::PostLoad

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 398 · prototype

```
UE_API void UGroomBindingAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0651.md#sym-650301)

<a id="sym-652574"></a>

## UGroomBindingAsset::PreSave

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 399 · prototype

```
UE_API void UGroomBindingAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0651.md#sym-650302)

<a id="sym-652575"></a>

## UGroomBindingAsset::PostSaveRoot

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 400 · prototype

```
UE_API void UGroomBindingAsset::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0651.md#sym-650303)

<a id="sym-652576"></a>

## UGroomBindingAsset::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 401 · prototype

```
UE_API void UGroomBindingAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0651.md#sym-650304)

<a id="sym-652577"></a>

## UGroomBindingAsset::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 402 · prototype

```
UE_API void UGroomBindingAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650287)

<a id="sym-652578"></a>

## UGroomBindingAsset::IsCompatible

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 404 · prototype

```
UE_API bool UGroomBindingAsset::IsCompatible(const USkeletalMesh * InSkeletalMesh,const UGroomBindingAsset * InBinding,bool bIssueWarning)
```

[Разбор связанной реализации](symbols-0651.md#sym-650305)

<a id="sym-652579"></a>

## UGroomBindingAsset::IsCompatible

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 405 · prototype

```
UE_API bool UGroomBindingAsset::IsCompatible(const UGeometryCache * InGeometryCache,const UGroomBindingAsset * InBinding,bool bIssueWarning)
```

[Разбор связанной реализации](symbols-0651.md#sym-650306)

<a id="sym-652580"></a>

## UGroomBindingAsset::IsCompatible

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 406 · prototype

```
UE_API bool UGroomBindingAsset::IsCompatible(const UGroomAsset * InGroom,const UGroomBindingAsset * InBinding,bool bIssueWarning)
```

[Разбор связанной реализации](symbols-0651.md#sym-650308)

<a id="sym-652581"></a>

## UGroomBindingAsset::IsBindingAssetValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 407 · prototype

```
UE_API bool UGroomBindingAsset::IsBindingAssetValid(const UGroomBindingAsset * InBinding,bool bIsBindingReloading,bool bIssueWarning)
```

[Разбор связанной реализации](symbols-0651.md#sym-650309)

<a id="sym-652582"></a>

## UGroomBindingAsset::HasValidTarget

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 410 · prototype

```
UE_API bool UGroomBindingAsset::HasValidTarget() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650310)

Комментарий исходника

```
Returns true if the target is not null and matches the binding type
```

<a id="sym-652583"></a>

## UGroomBindingAsset::GetAssetPathName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 413 · prototype

```
UE_API FName UGroomBindingAsset::GetAssetPathName(int32 LODIndex=-1)
```

[Разбор связанной реализации](symbols-0651.md#sym-650340)

Комментарий исходника

```
Helper function to return the asset path name, optionally joined with the LOD index if LODIndex > -1.
```

<a id="sym-652584"></a>

## UGroomBindingAsset::GetAssetHash

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 414 · function

```
uint32 UGroomBindingAsset::GetAssetHash() const
```

AST · строки 414–414

```
414 Возвращает AssetNameHash
```

<a id="sym-652585"></a>

## UGroomBindingAsset::GetOnGroomBindingAssetChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 417 · function

```
FOnGroomBindingAssetChanged & UGroomBindingAsset::GetOnGroomBindingAssetChanged()
```

Границы Ctags · строки 417–417

```
417 Возвращает OnGroomBindingAssetChanged
```

<a id="sym-652586"></a>

## UGroomBindingAsset::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 420 · prototype

```
UE_API void UGroomBindingAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650314)

Комментарий исходника

```
Part of UObject interface
```

<a id="sym-652587"></a>

## UGroomBindingAsset::InitResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 425 · prototype

```
UE_API void UGroomBindingAsset::InitResource()
```

[Разбор связанной реализации](symbols-0651.md#sym-650288)

Комментарий исходника

```
Initialize resources.
```

<a id="sym-652588"></a>

## UGroomBindingAsset::UpdateResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 428 · prototype

```
UE_API void UGroomBindingAsset::UpdateResource()
```

[Разбор связанной реализации](symbols-0651.md#sym-650289)

Комментарий исходника

```
Update resources.
```

<a id="sym-652589"></a>

## UGroomBindingAsset::ReleaseResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 431 · prototype

```
UE_API void UGroomBindingAsset::ReleaseResource(bool bResetLoadedSize)
```

[Разбор связанной реализации](symbols-0651.md#sym-650290)

Комментарий исходника

```
Release the hair strands resource.
```

<a id="sym-652590"></a>

## UGroomBindingAsset::StreamInForCPUAccess

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 440 · prototype

```
UE_API void UGroomBindingAsset::StreamInForCPUAccess(bool bWait)
```

[Разбор связанной реализации](symbols-0651.md#sym-650296)

Комментарий исходника

```
Stream in all of this binding's streamable resources and make them accessible from the CPU.

This is only needed for advanced use cases involving editing grooms or binding data.

@param bWait If true, this call will block until the resources have been streamed in
```

<a id="sym-652591"></a>

## UGroomBindingAsset::Reset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 442 · prototype

```
UE_API void UGroomBindingAsset::Reset()
```

[Разбор связанной реализации](symbols-0651.md#sym-650297)

<a id="sym-652592"></a>

## UGroomBindingAsset::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 445 · function

```
bool UGroomBindingAsset::IsValid() const
```

AST · строки 445–445

```
445 Возвращает bIsValid
```

<a id="sym-652593"></a>

## UGroomBindingAsset::IsAsyncTaskComplete

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 455 · function

```
bool UGroomBindingAsset::IsAsyncTaskComplete() const
```

AST · строки 455–458

```
457 Возвращает AsyncTask == nullptr || AsyncTask->IsWorkDone()
```

<a id="sym-652594"></a>

## UGroomBindingAsset::TryCancelAsyncTasks

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 460 · function

```
bool UGroomBindingAsset::TryCancelAsyncTasks()
```

AST · строки 460–471

```
462 Если (AsyncTask)
464   Если (AsyncTask->IsDone() || AsyncTask->Cancel())
466     Вызывает AsyncTask.Reset()
470 Возвращает AsyncTask == nullptr
```

<a id="sym-652595"></a>

## UGroomBindingAsset::ExecuteCacheDerivedDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 473 · prototype

```
UE_API void UGroomBindingAsset::ExecuteCacheDerivedDatas(FGroomBindingBuildContext & Context)
```

[Разбор связанной реализации](symbols-0651.md#sym-650326)

<a id="sym-652596"></a>

## UGroomBindingAsset::FinishCacheDerivedDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 474 · prototype

```
UE_API void UGroomBindingAsset::FinishCacheDerivedDatas(FGroomBindingBuildContext & Context)
```

[Разбор связанной реализации](symbols-0651.md#sym-650330)

<a id="sym-652597"></a>

## UGroomBindingAsset::GetClampedSourceMeshLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 475 · prototype

```
UE_API int32 UGroomBindingAsset::GetClampedSourceMeshLOD(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650331)

<a id="sym-652598"></a>

## UGroomBindingAsset::GetClampedTargetMeshMinLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 476 · prototype

```
UE_API int32 UGroomBindingAsset::GetClampedTargetMeshMinLOD(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650332)

<a id="sym-652599"></a>

## UGroomBindingAsset::IsCompiling

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 480 · function

```
bool UGroomBindingAsset::IsCompiling() const
```

AST · строки 480–483

```
482 Возвращает AsyncTask != nullptr || AccessedProperties.load(std::memory_order_relaxed) != 0
```

<a id="sym-652600"></a>

## UGroomBindingAsset::RecreateResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 488 · prototype

```
UE_API void UGroomBindingAsset::RecreateResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650361)

<a id="sym-652601"></a>

## UGroomBindingAsset::ChangeFeatureLevel

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 490 · prototype

```
UE_API void UGroomBindingAsset::ChangeFeatureLevel(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650362)

<a id="sym-652602"></a>

## UGroomBindingAsset::ChangePlatformLevel

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 492 · prototype

```
UE_API void UGroomBindingAsset::ChangePlatformLevel(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650363)

<a id="sym-652603"></a>

## UGroomBindingAsset::ChangeShaderPlatform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 493 · prototype

```
UE_API void UGroomBindingAsset::ChangeShaderPlatform(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0651.md#sym-650364)

<a id="sym-652604"></a>

## UGroomBindingAsset::WaitUntilAsyncPropertyReleased

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 496 · prototype

```
UE_API void UGroomBindingAsset::WaitUntilAsyncPropertyReleased(EGroomBindingAsyncProperties AsyncProperties,EGroomBindingAsyncPropertyLockType LockType) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650286)

<a id="sym-652605"></a>

## UGroomBindingAsset::AcquireAsyncProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 497 · function

```
void UGroomBindingAsset::AcquireAsyncProperty(uint64 AsyncProperties=MAX_uint64,EGroomBindingAsyncPropertyLockType LockType=EGroomBindingAsyncPropertyLockType::ReadWrite)
```

AST · строки 497–508

```
499 Если ((LockType & EGroomBindingAsyncPropertyLockType::ReadOnly) == EGroomBindingAsyncPropertyLockType::ReadOnly)
501   Обновляет AccessedProperties операцией |= с AsyncProperties
504 Если ((LockType & EGroomBindingAsyncPropertyLockType::WriteOnly) == EGroomBindingAsyncPropertyLockType::WriteOnly)
506   Обновляет ModifiedProperties операцией |= с AsyncProperties
```

<a id="sym-652606"></a>

## UGroomBindingAsset::ReleaseAsyncProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 510 · function

```
void UGroomBindingAsset::ReleaseAsyncProperty(uint64 AsyncProperties=MAX_uint64,EGroomBindingAsyncPropertyLockType LockType=EGroomBindingAsyncPropertyLockType::ReadWrite)
```

AST · строки 510–521

```
512 Если ((LockType & EGroomBindingAsyncPropertyLockType::ReadOnly) == EGroomBindingAsyncPropertyLockType::ReadOnly)
514   Обновляет AccessedProperties операцией &= с ~AsyncProperties
517 Если ((LockType & EGroomBindingAsyncPropertyLockType::WriteOnly) == EGroomBindingAsyncPropertyLockType::WriteOnly)
519   Обновляет ModifiedProperties операцией &= с ~AsyncProperties
```

<a id="sym-652607"></a>

## UGroomBindingAsset::FlushRenderingCommandIfUsed

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 523 · prototype

```
UE_API void UGroomBindingAsset::FlushRenderingCommandIfUsed(const UGroomBindingAsset * In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650295)

<a id="sym-652608"></a>

## UGroomBindingAsset::Build

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 536 · prototype

```
UE_API void UGroomBindingAsset::Build(FOnGroomBindingAssetBuildComplete CompletionDelegate)
```

[Разбор связанной реализации](symbols-0651.md#sym-650311)

Комментарий исходника

```
Build/rebuild a binding asset.

Avoid calling Build again while a build is already in progress on this asset, as this will
cause the Game Thread to block until the earlier build is finished.

Similarly, the Game Thread will block for a short time if a Groom Component is already using 
this binding asset, so if performance is critical avoid calling Build on bindings that are 
in use.
```

<a id="sym-652609"></a>

## UGroomBindingAsset::Build

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 537 · prototype

```
UE_API void UGroomBindingAsset::Build(const FOnGroomBindingAssetBuildCompleteNative & CompletionDelegate=FOnGroomBindingAssetBuildCompleteNative ())
```

[Разбор связанной реализации](symbols-0651.md#sym-650312)

<a id="sym-652610"></a>

## UGroomBindingAsset::Build

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 538 · prototype

```
UE_API void UGroomBindingAsset::Build(const FOnGroomBindingAssetBuildComplete & DynamicCompletionDelegate,const FOnGroomBindingAssetBuildCompleteNative & NativeCompletionDelegate)
```

[Разбор связанной реализации](symbols-0651.md#sym-650313)

<a id="sym-652611"></a>

## UGroomBindingAsset::BeginCacheDerivedDatas

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 541 · prototype

```
UE_API void UGroomBindingAsset::BeginCacheDerivedDatas(const FOnGroomBindingAssetBuildComplete & DynamicCompletionDelegate=FOnGroomBindingAssetBuildComplete (),const FOnGroomBindingAssetBuildCompleteNative & NativeCompletionDelegate=FOnGroomBindingAssetBuildCompleteNative ())
```

[Разбор связанной реализации](symbols-0651.md#sym-650322)

Комментарий исходника

```
Internal use only
```

<a id="sym-652612"></a>

## UGroomBindingAsset::HasAnyDependenciesCompiling

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 545 · prototype

```
UE_API bool UGroomBindingAsset::HasAnyDependenciesCompiling() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650298)

<a id="sym-652613"></a>

## UGroomBindingAsset::TryInitializeContextForMeshes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 548 · prototype

```
UE_API bool UGroomBindingAsset::TryInitializeContextForMeshes(FGroomBindingBuildContext & OutContext) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650325)

<a id="sym-652614"></a>

## UGroomBindingAsset::BeginCacheForCookedPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 556 · prototype

```
UE_API void UGroomBindingAsset::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0651.md#sym-650335)

<a id="sym-652615"></a>

## UGroomBindingAsset::ClearAllCachedCookedPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 557 · prototype

```
UE_API void UGroomBindingAsset::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0651.md#sym-650338)

<a id="sym-652616"></a>

## UGroomBindingAsset::GetCachedCookedPlatformData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 559 · prototype

```
UE_API TArray<FHairGroupPlatformData> * UGroomBindingAsset::GetCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-652617"></a>

## UGroomBindingAsset::InvalidateBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 561 · prototype

```
UE_API void UGroomBindingAsset::InvalidateBinding()
```

[Разбор связанной реализации](symbols-0651.md#sym-650300)

<a id="sym-652618"></a>

## UGroomBindingAsset::InvalidateBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 562 · prototype

```
UE_API void UGroomBindingAsset::InvalidateBinding(class USkeletalMesh *)
```

[Разбор связанной реализации](symbols-0651.md#sym-650299)

<a id="sym-652619"></a>

## UGroomBindingAsset::RegisterGroomDelegates

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 578 · prototype

```
UE_API void UGroomBindingAsset::RegisterGroomDelegates()
```

[Разбор связанной реализации](symbols-0651.md#sym-650345)

<a id="sym-652620"></a>

## UGroomBindingAsset::UnregisterGroomDelegates

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 579 · prototype

```
UE_API void UGroomBindingAsset::UnregisterGroomDelegates()
```

[Разбор связанной реализации](symbols-0651.md#sym-650344)

<a id="sym-652621"></a>

## UGroomBindingAsset::RegisterSkeletalMeshDelegates

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 580 · prototype

```
UE_API void UGroomBindingAsset::RegisterSkeletalMeshDelegates()
```

[Разбор связанной реализации](symbols-0651.md#sym-650347)

<a id="sym-652622"></a>

## UGroomBindingAsset::UnregisterSkeletalMeshDelegates

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 581 · prototype

```
UE_API void UGroomBindingAsset::UnregisterSkeletalMeshDelegates()
```

[Разбор связанной реализации](symbols-0651.md#sym-650346)

<a id="sym-652623"></a>

## FGroomBindingAssetMemoryStats::Get

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 615 · prototype

```
FGroomBindingAssetMemoryStats FGroomBindingAssetMemoryStats::Get(const UGroomBindingAsset::FHairGroupPlatformData & InCPU,const UGroomBindingAsset::FHairGroupResource & InGPU)
```

[Разбор связанной реализации](symbols-0651.md#sym-650019)

<a id="sym-652624"></a>

## FGroomBindingAssetMemoryStats::Accumulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 616 · prototype

```
void FGroomBindingAssetMemoryStats::Accumulate(const FGroomBindingAssetMemoryStats & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650020)

<a id="sym-652625"></a>

## FGroomBindingAssetMemoryStats::GetTotalCPUSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 617 · prototype

```
uint32 FGroomBindingAssetMemoryStats::GetTotalCPUSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650021)

<a id="sym-652626"></a>

## FGroomBindingAssetMemoryStats::GetTotalGPUSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingAsset.h, строка 618 · prototype

```
uint32 FGroomBindingAssetMemoryStats::GetTotalGPUSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650022)

<a id="sym-652627"></a>

## UE::Groom::IsRBFLocalSpaceEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 21 · prototype

```
UE_API bool UE::Groom::IsRBFLocalSpaceEnabled()
```

[Разбор связанной реализации](symbols-0651.md#sym-650366)

<a id="sym-652628"></a>

## FGroomBindingBuilder::FInput::FInput

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 28 · prototype

```
FGroomBindingBuilder::FInput::FInput()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652629"></a>

## FGroomBindingBuilder::FInput::FInput

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 29 · prototype

```
FGroomBindingBuilder::FInput::FInput(UGroomBindingAsset * BindingAsset,const ITargetPlatform * TargetPlatform,int32 InSourceMeshLOD,int32 InTargetMeshMinLOD)
```

[Разбор связанной реализации](symbols-0651.md#sym-650367)

<a id="sym-652630"></a>

## FGroomBindingBuilder::GetVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 53 · prototype

```
UE_API FString FGroomBindingBuilder::GetVersion()
```

[Разбор связанной реализации](symbols-0651.md#sym-650368)

<a id="sym-652631"></a>

## FGroomBindingBuilder::BuildBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 57 · prototype

```
UE_API bool FGroomBindingBuilder::BuildBinding(UGroomBindingAsset * BindingAsset,bool bInitResource)
```

[Разбор связанной реализации](symbols-0651.md#sym-650524)

Комментарий исходника

```
Build binding asset data
```

<a id="sym-652632"></a>

## FGroomBindingBuilder::BuildBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 61 · prototype

```
UE_API bool FGroomBindingBuilder::BuildBinding(UGroomBindingAsset * BindingAsset,uint32 InGroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650525)

Комментарий исходника

```
Build binding asset data
```

<a id="sym-652633"></a>

## FGroomBindingBuilder::BuildBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 66 · prototype

```
UE_API bool FGroomBindingBuilder::BuildBinding(const FInput & In,uint32 InGroupIndex,const ITargetPlatform * TargetPlatform,UGroomBindingAsset::FHairGroupPlatformData & Out)
```

Комментарий исходника

```
Build binding asset data

The caller must ensure that the referenced mesh LODs stay loaded until this function returns.
```

<a id="sym-652634"></a>

## FGroomBindingBuilder::GetRootData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 73 · prototype

```
UE_API void FGroomBindingBuilder::GetRootData(FHairStrandsRootData & Out,const FHairStrandsRootBulkData & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650526)

Комментарий исходника

```
Extract root data from bulk data
```

<a id="sym-652635"></a>

## GroomBinding_RBFWeighting::FPointsSampler::FPointsSampler

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 80 · prototype

```
UE_API GroomBinding_RBFWeighting::FPointsSampler::FPointsSampler(TArray<bool> & ValidPoints,const FVector3f * PointPositions,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-0651.md#sym-650468)

<a id="sym-652636"></a>

## GroomBinding_RBFWeighting::FPointsSampler::BuildPositions

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 83 · prototype

```
UE_API void GroomBinding_RBFWeighting::FPointsSampler::BuildPositions(const FVector3f * PointPositions)
```

[Разбор связанной реализации](symbols-0651.md#sym-650466)

Комментарий исходника

```
Build the sample position from the sample indices
```

<a id="sym-652637"></a>

## GroomBinding_RBFWeighting::FPointsSampler::FurthestPoint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 86 · prototype

```
UE_API void GroomBinding_RBFWeighting::FPointsSampler::FurthestPoint(const int32 NumPoints,const FVector3f * PointPositions,const uint32 SampleIndex,TArray<bool> & ValidPoints,TArray<float> & PointsDistance)
```

[Разбор связанной реализации](symbols-0651.md#sym-650467)

Комментарий исходника

```
Compute the furthest point
```

<a id="sym-652638"></a>

## GroomBinding_RBFWeighting::FPointsSampler::StartingPoint

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 89 · prototype

```
UE_API int32 GroomBinding_RBFWeighting::FPointsSampler::StartingPoint(const TArray<bool> & ValidPoints,int32 & NumPoints) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650465)

Комментарий исходника

```
Compute the starting point
```

<a id="sym-652639"></a>

## GroomBinding_RBFWeighting::FWeightsBuilder::FWeightsBuilder

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 101 · prototype

```
UE_API GroomBinding_RBFWeighting::FWeightsBuilder::FWeightsBuilder(const uint32 NumRows,const uint32 NumColumns,const FVector3f * SourcePositions,const FVector3f * TargetPositions,const bool bLocalSpace=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650469)

<a id="sym-652640"></a>

## GroomBinding_RBFWeighting::FWeightsBuilder::ComputeWeights

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingBuilder.h, строка 105 · prototype

```
UE_API void GroomBinding_RBFWeighting::FWeightsBuilder::ComputeWeights(const uint32 NumRows,const uint32 NumColumns)
```

[Разбор связанной реализации](symbols-0651.md#sym-650471)

Комментарий исходника

```
Compute the weights by inverting the matrix
```

<a id="sym-652641"></a>

## FGroomBindingCompilingManager::Get

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 21 · prototype

```
FGroomBindingCompilingManager & FGroomBindingCompilingManager::Get()
```

[Разбор связанной реализации](symbols-0651.md#sym-650547)

<a id="sym-652642"></a>

## FGroomBindingCompilingManager::IsAsyncCompilationEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 26 · prototype

```
bool FGroomBindingCompilingManager::IsAsyncCompilationEnabled() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650542)

Комментарий исходника

```
Returns true if the feature is currently activated.
```

<a id="sym-652643"></a>

## FGroomBindingCompilingManager::GetNumRemainingJobs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 31 · prototype

```
int32 FGroomBindingCompilingManager::GetNumRemainingJobs() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650548)

Комментарий исходника

```
Returns the number of outstanding compilations.
```

<a id="sym-652644"></a>

## FGroomBindingCompilingManager::AddGroomBindings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 36 · prototype

```
void FGroomBindingCompilingManager::AddGroomBindings(TArrayView<UGroomBindingAsset * const> InGroomBindingAssets)
```

[Разбор связанной реализации](symbols-0651.md#sym-650550)

Комментарий исходника

```
Adds groom binding assets compiled asynchronously so they are monitored.
```

<a id="sym-652645"></a>

## FGroomBindingCompilingManager::AddGroomBindingsWithPendingDependencies

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 41 · prototype

```
void FGroomBindingCompilingManager::AddGroomBindingsWithPendingDependencies(TArrayView<UGroomBindingAsset * const> InGroomBindingAssets)
```

[Разбор связанной реализации](symbols-0651.md#sym-650549)

Комментарий исходника

```
Register groom binding assets to compile once their dependencies are finished compiling.
```

<a id="sym-652646"></a>

## FGroomBindingCompilingManager::FinishCompilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 46 · prototype

```
void FGroomBindingCompilingManager::FinishCompilation(TArrayView<UGroomBindingAsset * const> InGroomBindingAssets)
```

[Разбор связанной реализации](symbols-0651.md#sym-650551)

Комментарий исходника

```
Blocks until completion of the requested groom binding assets.
```

<a id="sym-652647"></a>

## FGroomBindingCompilingManager::FinishAllCompilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 51 · prototype

```
void FGroomBindingCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-0651.md#sym-650560)

Комментарий исходника

```
Blocks until completion of all async groom binding asset compilation.
```

<a id="sym-652648"></a>

## FGroomBindingCompilingManager::IsAsyncCompilationAllowed

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 56 · prototype

```
bool FGroomBindingCompilingManager::IsAsyncCompilationAllowed(UGroomBindingAsset * InGroomBindingAsset) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650546)

Комментарий исходника

```
Returns if asynchronous compilation is allowed for this groom binding asset.
```

<a id="sym-652649"></a>

## FGroomBindingCompilingManager::GetBasePriority

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 61 · prototype

```
EQueuedWorkPriority FGroomBindingCompilingManager::GetBasePriority(UGroomBindingAsset * InGroomBindingAsset) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650538)

Комментарий исходника

```
Returns the priority at which the given groom binding asset should be scheduled.
```

<a id="sym-652650"></a>

## FGroomBindingCompilingManager::GetThreadPool

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 66 · prototype

```
FQueuedThreadPool * FGroomBindingCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650539)

Комментарий исходника

```
Returns the threadpool where groom binding asset compilation should be scheduled.
```

<a id="sym-652651"></a>

## FGroomBindingCompilingManager::Shutdown

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 71 · prototype

```
void FGroomBindingCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-0651.md#sym-650541)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-652652"></a>

## FGroomBindingCompilingManager::FGroomBindingCompilingManager

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 74 · prototype

```
FGroomBindingCompilingManager::FGroomBindingCompilingManager()
```

[Разбор связанной реализации](symbols-0651.md#sym-650530)

<a id="sym-652653"></a>

## FGroomBindingCompilingManager::GetAssetTypeName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 76 · prototype

```
FName FGroomBindingCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650534)

<a id="sym-652654"></a>

## FGroomBindingCompilingManager::GetAssetNameFormat

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 77 · prototype

```
FTextFormat FGroomBindingCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650535)

<a id="sym-652655"></a>

## FGroomBindingCompilingManager::GetDependentTypeNames

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 78 · prototype

```
TArrayView<FName> FGroomBindingCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650536)

<a id="sym-652656"></a>

## FGroomBindingCompilingManager::GetNumRemainingAssets

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 79 · prototype

```
int32 FGroomBindingCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650537)

<a id="sym-652657"></a>

## FGroomBindingCompilingManager::ProcessAsyncTasks

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 80 · prototype

```
void FGroomBindingCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650563)

<a id="sym-652658"></a>

## FGroomBindingCompilingManager::FinishCompilationForObjects

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 82 · prototype

```
void FGroomBindingCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-0651.md#sym-650561)

<a id="sym-652659"></a>

## FGroomBindingCompilingManager::FinishCompilationsForGame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 92 · prototype

```
void FGroomBindingCompilingManager::FinishCompilationsForGame()
```

[Разбор связанной реализации](symbols-0651.md#sym-650559)

<a id="sym-652660"></a>

## FGroomBindingCompilingManager::Reschedule

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 93 · prototype

```
void FGroomBindingCompilingManager::Reschedule()
```

[Разбор связанной реализации](symbols-0651.md#sym-650558)

<a id="sym-652661"></a>

## FGroomBindingCompilingManager::ProcessGroomBindingAssets

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 94 · prototype

```
void FGroomBindingCompilingManager::ProcessGroomBindingAssets(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-0651.md#sym-650562)

<a id="sym-652662"></a>

## FGroomBindingCompilingManager::UpdateCompilationNotification

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 95 · prototype

```
void FGroomBindingCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-0651.md#sym-650543)

<a id="sym-652663"></a>

## FGroomBindingCompilingManager::AttachDependencies

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 97 · prototype

```
void FGroomBindingCompilingManager::AttachDependencies(UGroomBindingAsset * GroomBindingAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650531)

<a id="sym-652664"></a>

## FGroomBindingCompilingManager::DetachDependencies

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 98 · prototype

```
void FGroomBindingCompilingManager::DetachDependencies(UGroomBindingAsset * GroomBindingAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650532)

<a id="sym-652665"></a>

## FGroomBindingCompilingManager::SchedulePendingCompilations

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 99 · prototype

```
void FGroomBindingCompilingManager::SchedulePendingCompilations()
```

[Разбор связанной реализации](symbols-0651.md#sym-650557)

<a id="sym-652666"></a>

## FGroomBindingCompilingManager::PostCompilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 100 · prototype

```
void FGroomBindingCompilingManager::PostCompilation(UGroomBindingAsset * GroomBindingAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650545)

<a id="sym-652667"></a>

## FGroomBindingCompilingManager::PostCompilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 101 · prototype

```
void FGroomBindingCompilingManager::PostCompilation(TArrayView<UGroomBindingAsset * const> InGroomBindingAssets)
```

[Разбор связанной реализации](symbols-0651.md#sym-650544)

<a id="sym-652668"></a>

## FGroomBindingCompilingManager::OnPostReachabilityAnalysis

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBindingCompiler.h, строка 102 · prototype

```
void FGroomBindingCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-0651.md#sym-650533)

<a id="sym-652669"></a>

## UGroomBlueprintLibrary::CreateNewGroomBindingAssetWithPath

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBlueprintLibrary.h, строка 31 · prototype

```
UE_API UGroomBindingAsset * UGroomBlueprintLibrary::CreateNewGroomBindingAssetWithPath(const FString & InDesiredPackagePath,UGroomAsset * InGroomAsset,USkeletalMesh * InSkeletalMesh,int32 InNumInterpolationPoints=100,USkeletalMesh * InSourceSkeletalMeshForTransfer=nullptr,int32 InMatchingSection=0)
```

[Разбор связанной реализации](symbols-0651.md#sym-650564)

Комментарий исходника

```
Create a new groom binding asset within the contents space of the project.
@param InDesiredPackagePath The package path to use for the groom binding
@param InGroomAsset Groom asset for binding
@param InSkeletalMesh Skeletal mesh on which the groom should be bound to
@param InNumInterpolationPoints Number of point used for RBF constraint (if used)
@param InSourceSkeletalMeshForTransfer Skeletal mesh on which the groom was authored. This should be used only if the skeletal mesh on which the groom is attached to, does not match the rest pose of the groom
```

<a id="sym-652670"></a>

## UGroomBlueprintLibrary::CreateNewGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBlueprintLibrary.h, строка 47 · prototype

```
UE_API UGroomBindingAsset * UGroomBlueprintLibrary::CreateNewGroomBindingAsset(UGroomAsset * InGroomAsset,USkeletalMesh * InSkeletalMesh,int32 InNumInterpolationPoints=100,USkeletalMesh * InSourceSkeletalMeshForTransfer=nullptr,int32 InMatchingSection=0)
```

[Разбор связанной реализации](symbols-0651.md#sym-650565)

Комментарий исходника

```
Create a new groom binding asset within the contents space of the project. The asset name will be auto generated based on the groom asset name and the skeletal asset name
@param InGroomAsset Groom asset for binding
@param InSkeletalMesh Skeletal mesh on which the groom should be bound to
@param InNumInterpolationPoints (Optional) Number of point used for RBF constraint
@param InSourceSkeletalMeshForTransfer  (Optional) Skeletal mesh on which the groom was authored. This should be used only if the skeletal mesh on which the groom is attached to, does not match the rest pose of the groom
```

<a id="sym-652671"></a>

## UGroomBlueprintLibrary::CreateNewGeometryCacheGroomBindingAssetWithPath

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBlueprintLibrary.h, строка 63 · prototype

```
UE_API UGroomBindingAsset * UGroomBlueprintLibrary::CreateNewGeometryCacheGroomBindingAssetWithPath(const FString & DesiredPackagePath,UGroomAsset * GroomAsset,UGeometryCache * GeometryCache,int32 NumInterpolationPoints=100,UGeometryCache * SourceGeometryCacheForTransfer=nullptr,int32 MatchingSection=0)
```

[Разбор связанной реализации](symbols-0651.md#sym-650566)

Комментарий исходника

```
Create a new groom binding asset within the contents space of the project.
@param DesiredPackagePath The package path to use for the groom binding
@param GroomAsset Groom asset for binding
@param SkeletalMesh Skeletal mesh on which the groom should be bound to
@param NumInterpolationPoints Number of point used for RBF constraint (if used)
@param SourceSkeletalMeshForTransfer Skeletal mesh on which the groom was authored. This should be used only if the skeletal mesh on which the groom is attached to, does not match the rest pose of the groom
```

<a id="sym-652672"></a>

## UGroomBlueprintLibrary::CreateNewGeometryCacheGroomBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBlueprintLibrary.h, строка 79 · prototype

```
UE_API UGroomBindingAsset * UGroomBlueprintLibrary::CreateNewGeometryCacheGroomBindingAsset(UGroomAsset * GroomAsset,UGeometryCache * GeometryCache,int32 NumInterpolationPoints=100,UGeometryCache * SourceGeometryCacheForTransfer=nullptr,int32 MatchingSection=0)
```

[Разбор связанной реализации](symbols-0651.md#sym-650567)

Комментарий исходника

```
Create a new groom binding asset within the contents space of the project. The asset name will be auto generated based on the groom asset name and the skeletal asset name
@param GroomAsset Groom asset for binding
@param SkeletalMesh Skeletal mesh on which the groom should be bound to
@param NumInterpolationPoints (Optional) Number of point used for RBF constraint
@param SourceSkeletalMeshForTransfer  (Optional) Skeletal mesh on which the groom was authored. This should be used only if the skeletal mesh on which the groom is attached to, does not match the rest pose of the groom
```

<a id="sym-652673"></a>

## UGroomBlueprintLibrary::IsHairStrandsSupportedInWorld

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBlueprintLibrary.h, строка 92 · prototype

```
UE_API bool UGroomBlueprintLibrary::IsHairStrandsSupportedInWorld(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0651.md#sym-650568)

Комментарий исходника

```
Check for strands support in the world of a given Actor Component
@param InWorld The world to check
@return true if strands are going to be rendered for the world's scene and false otherwise
```

<a id="sym-652674"></a>

## FHairStrandsVoxelData::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 48 · prototype

```
FData FHairStrandsVoxelData::GetData(const FVector3f & P) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650643)

Комментарий исходника

```
Return the (closest) FData corresponding to position P
```

<a id="sym-652675"></a>

## FHairStrandsVoxelData::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 49 · function

```
bool FHairStrandsVoxelData::IsValid() const
```

AST · строки 49–49

```
49 Возвращает Datas.Num() > 0
```

<a id="sym-652676"></a>

## FGroomBuilder::GetVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 61 · prototype

```
UE_API FString FGroomBuilder::GetVersion()
```

[Разбор связанной реализации](symbols-0651.md#sym-650571)

<a id="sym-652677"></a>

## FGroomBuilder::BuildHairDescriptionGroups

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 64 · prototype

```
UE_API bool FGroomBuilder::BuildHairDescriptionGroups(const FHairDescription & HairDescription,FHairDescriptionGroups & Out,const bool bAllowAddEndControlPoint=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650612)

Комментарий исходника

```
1. Build hair *group* description based on the hair description. This builds HairStrandsRawData.
```

<a id="sym-652678"></a>

## FGroomBuilder::BuildData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 70 · prototype

```
UE_API void FGroomBuilder::BuildData(const FHairDescriptionGroup & InHairDescriptionGroup,const FHairGroupsInterpolation & InSettings,FHairGroupInfo & OutGroupInfo,FHairStrandsDatas & OutStrands,FHairStrandsDatas & OutGuides,const bool bAllowCurveReordering=true,const bool bApplyDecimation=true,const bool bBuildSourceMapping=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650617)

Комментарий исходника

```
2.a Build FHairStrandsDatas from HairDescriptionGroups(HairStrandsRawData) and DecimationSettings (Strands / Guides)
```

<a id="sym-652679"></a>

## FGroomBuilder::BuildData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 80 · prototype

```
UE_API void FGroomBuilder::BuildData(const FHairDescriptionGroup & InHairDescriptionGroup,const FHairGroupsInterpolation & InSettings,FHairStrandsDatas & OutStrands,FHairStrandsDatas & OutGuides,const bool bAllowCurveReordering=true,const bool bApplyDecimation=true,const bool bBuildSourceMapping=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650616)

<a id="sym-652680"></a>

## FGroomBuilder::BuildData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 91 · prototype

```
UE_API void FGroomBuilder::BuildData(const FHairStrandsRawDatas & In,FHairStrandsDatas & Out)
```

[Разбор связанной реализации](symbols-0651.md#sym-650615)

Комментарий исходника

```
2.b Build FHairStrandsDatas from a FHairStrandsRawDatas (Strands / Guides)
```

<a id="sym-652681"></a>

## FGroomBuilder::BuildBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 94 · prototype

```
UE_API void FGroomBuilder::BuildBulkData(const FHairGroupInfo & InInfo,const FHairStrandsDatas & InData,FHairStrandsBulkData & OutBulkData,bool bAllowCompression)
```

[Разбор связанной реализации](symbols-0651.md#sym-650618)

Комментарий исходника

```
3. Build bulk data from a FHairStrandsDatas (Strands / Guides)
```

<a id="sym-652682"></a>

## FGroomBuilder::BuildInterplationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 101 · prototype

```
UE_API void FGroomBuilder::BuildInterplationData(const FHairGroupInfo & InInfo,const FHairStrandsDatas & InRenData,const FHairStrandsDatas & InSimData,const FHairInterpolationSettings & InInterpolationSettings,FHairStrandsInterpolationDatas & OutInterpolationData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650619)

Комментарий исходника

```
4. Build interplation data based on the hairStrands data
```

<a id="sym-652683"></a>

## FGroomBuilder::BuildInterplationBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 109 · prototype

```
UE_API void FGroomBuilder::BuildInterplationBulkData(const FHairStrandsDatas & InSimData,const FHairStrandsInterpolationDatas & InInterpolationData,FHairStrandsInterpolationBulkData & OutInterpolationData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650620)

Комментарий исходника

```
5. Build interplation bulk data
```

<a id="sym-652684"></a>

## FGroomBuilder::BuildClusterBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 115 · prototype

```
UE_API void FGroomBuilder::BuildClusterBulkData(const FHairStrandsDatas & InRenData,const float InGroomAssetRadius,const FHairGroupsLOD & InSettings,FHairStrandsClusterBulkData & OutClusterData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650658)

Комментарий исходника

```
6. Build cluster data
```

<a id="sym-652685"></a>

## FGroomBuilder::VoxelizeGroupIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 122 · prototype

```
UE_API void FGroomBuilder::VoxelizeGroupIndex(const FHairDescriptionGroups & In,FHairStrandsVoxelData & Out)
```

[Разбор связанной реализации](symbols-0651.md#sym-650644)

Комментарий исходника

```
Optional: Voxelize hair group index
```

<a id="sym-652686"></a>

## FGroomBuilder::BuildRenderCurveResourceBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 126 · prototype

```
UE_API void FGroomBuilder::BuildRenderCurveResourceBulkData(const FHairStrandsDatas & In,FRenderCurveResourceData & Out)
```

[Разбор связанной реализации](symbols-0651.md#sym-650673)

<a id="sym-652687"></a>

## FStrandsPositionOutput::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 143 · function

```
bool FStrandsPositionOutput::IsValid() const
```

Результат определяет оператор == для левого операнда Status и правого операнда 0.

AST · строки 143–143

```
143 Возвращает Status == 0
```

<a id="sym-652688"></a>

## RequestStrandsPosition

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomBuilder.h, строка 146 · prototype

```
bool RequestStrandsPosition(const UGroomComponent * Component,TSharedPtr<FStrandsPositionOutput> Output,const bool bReadGuides=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650668)

<a id="sym-652689"></a>

## UGroomCache::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 28 · prototype

```
UE_API void UGroomCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650674)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-652690"></a>

## UGroomCache::GetAssetRegistryTags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 29 · prototype

```
UE_API void UGroomCache::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650676)

<a id="sym-652691"></a>

## UGroomCache::GetAssetRegistryTags

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 31 · prototype

```
UE_API void UGroomCache::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650675)

<a id="sym-652692"></a>

## UGroomCache::Initialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 34 · prototype

```
UE_API void UGroomCache::Initialize(EGroomCacheType Type)
```

[Разбор связанной реализации](symbols-0651.md#sym-650677)

<a id="sym-652693"></a>

## UGroomCache::GetStartFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 35 · prototype

```
UE_API int32 UGroomCache::GetStartFrame() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650678)

<a id="sym-652694"></a>

## UGroomCache::GetEndFrame

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 36 · prototype

```
UE_API int32 UGroomCache::GetEndFrame() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650679)

<a id="sym-652695"></a>

## UGroomCache::GetDuration

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 39 · prototype

```
UE_API float UGroomCache::GetDuration() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650680)

Комментарий исходника

```
~ Begin IChaosCacheData interface
```

<a id="sym-652696"></a>

## UGroomCache::GetFrameNumberAtTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 43 · prototype

```
UE_API int32 UGroomCache::GetFrameNumberAtTime(const float Time,bool bLooping) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650681)

Комментарий исходника

```
Get the frame number at the specified time within the animation range which might not start at 0
```

<a id="sym-652697"></a>

## UGroomCache::GetFrameIndexAtTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 46 · prototype

```
UE_API int32 UGroomCache::GetFrameIndexAtTime(const float Time,bool bLooping) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650682)

Комментарий исходника

```
Get the (floored) frame index at the specified time with the index 0 being the start of the animation
```

<a id="sym-652698"></a>

## UGroomCache::GetFrameIndicesAtTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 49 · prototype

```
UE_API void UGroomCache::GetFrameIndicesAtTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InterpolationFactor)
```

[Разбор связанной реализации](symbols-0651.md#sym-650683)

Комментарий исходника

```
Get the frame indices and interpolation factor between them that correspond to the specified time
```

<a id="sym-652699"></a>

## UGroomCache::GetFrameIndicesForTimeRange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 52 · prototype

```
UE_API void UGroomCache::GetFrameIndicesForTimeRange(float StartTime,float EndTime,bool Looping,TArray<int32> & OutFrameIndices)
```

[Разбор связанной реализации](symbols-0651.md#sym-650684)

Комментарий исходника

```
Get the frame indices that correspond to the specified time range
```

<a id="sym-652700"></a>

## UGroomCache::GetGroomDataAtTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 54 · prototype

```
UE_API bool UGroomCache::GetGroomDataAtTime(float Time,bool bLooping,FGroomCacheAnimationData & AnimData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650685)

<a id="sym-652701"></a>

## UGroomCache::GetGroomDataAtFrameIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 55 · prototype

```
UE_API bool UGroomCache::GetGroomDataAtFrameIndex(int32 FrameIndex,FGroomCacheAnimationData & AnimData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650686)

<a id="sym-652702"></a>

## UGroomCache::SetGroomAnimationInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 57 · prototype

```
UE_API void UGroomCache::SetGroomAnimationInfo(const FGroomAnimationInfo & AnimInfo)
```

[Разбор связанной реализации](symbols-0651.md#sym-650687)

<a id="sym-652703"></a>

## UGroomCache::GetGroomAnimationInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 58 · function

```
const FGroomAnimationInfo & UGroomCache::GetGroomAnimationInfo() const
```

Границы Ctags · строки 58–58

```
58 Возвращает GroomCacheInfo.AnimationInfo
```

<a id="sym-652704"></a>

## UGroomCache::GetType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 60 · prototype

```
UE_API EGroomCacheType UGroomCache::GetType() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650688)

<a id="sym-652705"></a>

## UGroomCache::GetChunks

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 62 · function

```
TArray<FGroomCacheChunk> & UGroomCache::GetChunks()
```

Границы Ctags · строки 62–62

```
62 Возвращает Chunks
```

<a id="sym-652706"></a>

## UGroomCache::AddAssetUserData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 78 · prototype

```
UE_API void UGroomCache::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650689)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-652707"></a>

## UGroomCache::RemoveUserDataOfClass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 79 · prototype

```
UE_API void UGroomCache::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0651.md#sym-650691)

<a id="sym-652708"></a>

## UGroomCache::GetAssetUserDataOfClass

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 80 · prototype

```
UE_API UAssetUserData * UGroomCache::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0651.md#sym-650690)

<a id="sym-652709"></a>

## UGroomCache::GetAssetUserDataArray

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 81 · prototype

```
UE_API const TArray<UAssetUserData * > * UGroomCache::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650692)

<a id="sym-652710"></a>

## FGroomCacheChunk::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 108 · prototype

```
void FGroomCacheChunk::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650693)

<a id="sym-652711"></a>

## FGroomCacheProcessor::FGroomCacheProcessor

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 115 · prototype

```
UE_API FGroomCacheProcessor::FGroomCacheProcessor(EGroomCacheType InType,EGroomCacheAttributes InAttributes)
```

[Разбор связанной реализации](symbols-0651.md#sym-650694)

<a id="sym-652712"></a>

## FGroomCacheProcessor::AddGroomSample

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 117 · prototype

```
UE_API void FGroomCacheProcessor::AddGroomSample(TArray<FGroomCacheInputData> && GroomData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650695)

<a id="sym-652713"></a>

## FGroomCacheProcessor::TransferChunks

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 118 · prototype

```
UE_API void FGroomCacheProcessor::TransferChunks(UGroomCache * GroomCache)
```

[Разбор связанной реализации](symbols-0651.md#sym-650696)

<a id="sym-652714"></a>

## FGroomCacheProcessor::GetType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 119 · function

```
EGroomCacheType FGroomCacheProcessor::GetType() const
```

AST · строки 119–119

```
119 Возвращает Type
```

<a id="sym-652715"></a>

## UE::Groom::BuildGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 130 · prototype

```
void UE::Groom::BuildGroomCache(FGroomCacheProcessor & Processor,const FGroomAnimationInfo & AnimInfo,UGroomCache * GroomCache)
```

[Разбор связанной реализации](symbols-0651.md#sym-650697)

Комментарий исходника

```
Build (create and fill) a groom cache from a processor
```

<a id="sym-652716"></a>

## UE::Groom::BuildGroupsData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCache.h, строка 133 · prototype

```
bool UE::Groom::BuildGroupsData(const FHairDescription & HairDescription,const TArray<FHairGroupPlatformData> & PlatformData,TArray<FHairGroupInfoWithVisibility> & VisibilityData,const TArray<FHairGroupsInterpolation> & InterpolationData,TArray<FGroomCacheInputData> & GroupsData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650698)

Комментарий исходника

```
Build the groom groups data
```

<a id="sym-652717"></a>

## FGroomAnimationInfo::FGroomAnimationInfo

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 37 · prototype

```
UE_API FGroomAnimationInfo::FGroomAnimationInfo()
```

[Разбор связанной реализации](symbols-0651.md#sym-650700)

<a id="sym-652718"></a>

## FGroomAnimationInfo::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 63 · prototype

```
UE_API bool FGroomAnimationInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650701)

<a id="sym-652719"></a>

## FGroomCacheInfo::GetCurrentVersion

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 105 · prototype

```
int32 FGroomCacheInfo::GetCurrentVersion()
```

[Разбор связанной реализации](symbols-0651.md#sym-650702)

Комментарий исходника

```
The serialization version of the GroomCache data
```

<a id="sym-652720"></a>

## FGroomCacheVertexData::FGroomCacheVertexData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 120 · prototype

```
FGroomCacheVertexData::FGroomCacheVertexData()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652721"></a>

## FGroomCacheVertexData::FGroomCacheVertexData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 121 · prototype

```
FGroomCacheVertexData::FGroomCacheVertexData(struct FHairStrandsPoints && PointsData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650703)

<a id="sym-652722"></a>

## FGroomCacheVertexData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 132 · prototype

```
void FGroomCacheVertexData::Serialize(FArchive & Ar,int32 Version,EGroomCacheAttributes InAttributes)
```

[Разбор связанной реализации](symbols-0651.md#sym-650704)

<a id="sym-652723"></a>

## FGroomCacheStrandData::FGroomCacheStrandData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 138 · prototype

```
FGroomCacheStrandData::FGroomCacheStrandData()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652724"></a>

## FGroomCacheStrandData::FGroomCacheStrandData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 139 · prototype

```
FGroomCacheStrandData::FGroomCacheStrandData(struct FHairStrandsCurves && CurvesData,float InMaxLength,float InMaxRadius)
```

[Разбор связанной реализации](symbols-0651.md#sym-650705)

<a id="sym-652725"></a>

## FGroomCacheStrandData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 145 · prototype

```
void FGroomCacheStrandData::Serialize(FArchive & Ar,int32 Version,EGroomCacheAttributes InAttributes)
```

[Разбор связанной реализации](symbols-0651.md#sym-650706)

<a id="sym-652726"></a>

## FGroomCacheGroupData::FGroomCacheGroupData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 151 · prototype

```
FGroomCacheGroupData::FGroomCacheGroupData()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652727"></a>

## FGroomCacheGroupData::FGroomCacheGroupData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 152 · prototype

```
FGroomCacheGroupData::FGroomCacheGroupData(struct FHairStrandsDatas && GroupData)
```

[Разбор связанной реализации](symbols-0651.md#sym-650707)

<a id="sym-652728"></a>

## FGroomCacheGroupData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 159 · prototype

```
void FGroomCacheGroupData::Serialize(FArchive & Ar,int32 Version,EGroomCacheAttributes InAttributes)
```

[Разбор связанной реализации](symbols-0651.md#sym-650708)

<a id="sym-652729"></a>

## FGroomCacheAnimationData::FGroomCacheAnimationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 172 · prototype

```
FGroomCacheAnimationData::FGroomCacheAnimationData()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652730"></a>

## FGroomCacheAnimationData::FGroomCacheAnimationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 173 · prototype

```
FGroomCacheAnimationData::FGroomCacheAnimationData(TArray<struct FGroomCacheInputData> && HairGroupData,int32 Version,EGroomCacheType Type,EGroomCacheAttributes Attributes)
```

[Разбор связанной реализации](symbols-0651.md#sym-650709)

<a id="sym-652731"></a>

## FGroomCacheAnimationData::Serialize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 179 · prototype

```
void FGroomCacheAnimationData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0651.md#sym-650710)

<a id="sym-652732"></a>

## IGroomCacheBuffers::~IGroomCacheBuffers

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 186 · prototype

```
IGroomCacheBuffers::~IGroomCacheBuffers()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652733"></a>

## IGroomCacheBuffers::GetCurrentFrameBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 188 · prototype

```
const FGroomCacheAnimationData & IGroomCacheBuffers::GetCurrentFrameBuffer()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652734"></a>

## IGroomCacheBuffers::GetNextFrameBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 189 · prototype

```
const FGroomCacheAnimationData & IGroomCacheBuffers::GetNextFrameBuffer()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652735"></a>

## IGroomCacheBuffers::GetCurrentFrameIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 191 · prototype

```
int32 IGroomCacheBuffers::GetCurrentFrameIndex() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652736"></a>

## IGroomCacheBuffers::GetNextFrameIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 192 · prototype

```
int32 IGroomCacheBuffers::GetNextFrameIndex() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652737"></a>

## IGroomCacheBuffers::GetInterpolationFactor

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 193 · prototype

```
float IGroomCacheBuffers::GetInterpolationFactor() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652738"></a>

## IGroomCacheBuffers::GetCriticalSection

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheData.h, строка 195 · function

```
FCriticalSection * IGroomCacheBuffers::GetCriticalSection()
```

Применяет унарный оператор & к CriticalSection и возвращает результат.

AST · строки 195–195

```
195 Возвращает &CriticalSection
```

<a id="sym-652739"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheImportOptions.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(EGroomCacheImportType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-652740"></a>

## IGroomCacheStreamingManager::~IGroomCacheStreamingManager

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 12 · prototype

```
IGroomCacheStreamingManager::~IGroomCacheStreamingManager()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652741"></a>

## IGroomCacheStreamingManager::Get

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 14 · prototype

```
struct:IGroomCacheStreamingManager & IGroomCacheStreamingManager::Get()
```

[Разбор связанной реализации](symbols-0651.md#sym-650762)

<a id="sym-652742"></a>

## IGroomCacheStreamingManager::Register

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 15 · prototype

```
void IGroomCacheStreamingManager::Register()
```

[Разбор связанной реализации](symbols-0651.md#sym-650763)

<a id="sym-652743"></a>

## IGroomCacheStreamingManager::Unregister

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 16 · prototype

```
void IGroomCacheStreamingManager::Unregister()
```

[Разбор связанной реализации](symbols-0651.md#sym-650764)

<a id="sym-652744"></a>

## IGroomCacheStreamingManager::RegisterComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 19 · prototype

```
void IGroomCacheStreamingManager::RegisterComponent(UGroomComponent * GroomComponent)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652745"></a>

## IGroomCacheStreamingManager::UnregisterComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 22 · prototype

```
void IGroomCacheStreamingManager::UnregisterComponent(UGroomComponent * GroomComponent)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652746"></a>

## IGroomCacheStreamingManager::PrefetchData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 28 · prototype

```
void IGroomCacheStreamingManager::PrefetchData(UGroomComponent * GroomComponent)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652747"></a>

## IGroomCacheStreamingManager::MapAnimationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 37 · prototype

```
const struct FGroomCacheAnimationData * IGroomCacheStreamingManager::MapAnimationData(const UGroomCache * GroomCache,uint32 ChunkIndex)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652748"></a>

## IGroomCacheStreamingManager::UnmapAnimationData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 46 · prototype

```
void IGroomCacheStreamingManager::UnmapAnimationData(const UGroomCache * GroomCache,uint32 ChunkIndex)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652749"></a>

## IGroomCacheStreamingManager::Shutdown

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomCacheStreamingManager.h, строка 49 · prototype

```
void IGroomCacheStreamingManager::Shutdown()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-652750"></a>

## UGroomComponent::UpdateHairSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 110 · prototype

```
UE_API void UGroomComponent::UpdateHairSimulation()
```

[Разбор связанной реализации](symbols-0651.md#sym-650843)

Комментарий исходника

```
Update Niagara components
```

<a id="sym-652751"></a>

## UGroomComponent::ReleaseHairSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 113 · prototype

```
UE_API void UGroomComponent::ReleaseHairSimulation()
```

[Разбор связанной реализации](symbols-0651.md#sym-650840)

Комментарий исходника

```
Release Niagara components
```

<a id="sym-652752"></a>

## UGroomComponent::ReleaseHairSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 114 · prototype

```
UE_API void UGroomComponent::ReleaseHairSimulation(const int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650841)

<a id="sym-652753"></a>

## UGroomComponent::CreateHairSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 117 · prototype

```
UE_API void UGroomComponent::CreateHairSimulation(const int32 GroupIndex,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650842)

Комментарий исходника

```
Create per Group/LOD the Niagara component
```

<a id="sym-652754"></a>

## UGroomComponent::SwitchSimulationLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 120 · prototype

```
UE_API void UGroomComponent::SwitchSimulationLOD(const int32 PreviousLOD,const int32 CurrentLOD,const EHairLODSelectionType InLODSelectionType)
```

[Разбор связанной реализации](symbols-0651.md#sym-650844)

Комментарий исходника

```
Enable/Disable hair simulation while transitioning from one LOD to another one
```

<a id="sym-652755"></a>

## UGroomComponent::IsSimulationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 123 · prototype

```
UE_API bool UGroomComponent::IsSimulationEnable(int32 GroupIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650838)

Комментарий исходника

```
Check if the simulation is enabled or not
```

<a id="sym-652756"></a>

## UGroomComponent::IsDeformationEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 126 · prototype

```
UE_API bool UGroomComponent::IsDeformationEnable(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650839)

Комментарий исходника

```
Check if the deformation is enabled or not (from the rigged guides or from the solver deformer)
```

<a id="sym-652757"></a>

## UGroomComponent::UpdateHairGroupsDesc

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 129 · prototype

```
UE_API void UGroomComponent::UpdateHairGroupsDesc()
```

[Разбор связанной реализации](symbols-0651.md#sym-650837)

Комментарий исходника

```
Update Group Description
```

<a id="sym-652758"></a>

## UGroomComponent::UpdateHairGroupsDescAndInvalidateRenderState

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 130 · prototype

```
UE_API void UGroomComponent::UpdateHairGroupsDescAndInvalidateRenderState(bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650877)

<a id="sym-652759"></a>

## UGroomComponent::UpdateSimulatedGroups

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 133 · prototype

```
UE_API void UGroomComponent::UpdateSimulatedGroups()
```

[Разбор связанной реализации](symbols-0651.md#sym-650892)

Комментарий исходника

```
Update simulated groups
```

<a id="sym-652760"></a>

## UGroomComponent::GetResourceSizeEx

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 136 · prototype

```
UE_API void UGroomComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0651.md#sym-650943)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-652761"></a>

## UGroomComponent::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 137 · prototype

```
UE_API uint32 UGroomComponent::GetResourcesSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650944)

<a id="sym-652762"></a>

## UGroomComponent::OnRegister

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 141 · prototype

```
UE_API void UGroomComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0651.md#sym-650905)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-652763"></a>

## UGroomComponent::OnUnregister

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 142 · prototype

```
UE_API void UGroomComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0651.md#sym-650906)

<a id="sym-652764"></a>

## UGroomComponent::OnComponentDestroyed

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 143 · prototype

```
UE_API void UGroomComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0651.md#sym-650909)

<a id="sym-652765"></a>

## UGroomComponent::BeginDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 144 · prototype

```
UE_API void UGroomComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0651.md#sym-650907)

<a id="sym-652766"></a>

## UGroomComponent::FinishDestroy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 145 · prototype

```
UE_API void UGroomComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-0651.md#sym-650908)

<a id="sym-652767"></a>

## UGroomComponent::OnAttachmentChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 146 · prototype

```
UE_API void UGroomComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0651.md#sym-650910)

<a id="sym-652768"></a>

## UGroomComponent::DetachFromComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 147 · prototype

```
UE_API void UGroomComponent::DetachFromComponent(const FDetachmentTransformRules & DetachmentRules)
```

[Разбор связанной реализации](symbols-0651.md#sym-650911)

<a id="sym-652769"></a>

## UGroomComponent::TickComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 148 · prototype

```
UE_API void UGroomComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0651.md#sym-650924)

<a id="sym-652770"></a>

## UGroomComponent::CreateRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 150 · prototype

```
UE_API void UGroomComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0651.md#sym-650928)

<a id="sym-652771"></a>

## UGroomComponent::SendRenderDynamicData_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 151 · prototype

```
UE_API void UGroomComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0651.md#sym-650926)

<a id="sym-652772"></a>

## UGroomComponent::DestroyRenderState_Concurrent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 152 · prototype

```
UE_API void UGroomComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0651.md#sym-650929)

<a id="sym-652773"></a>

## UGroomComponent::RequiresGameThreadEndOfFrameRecreate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 153 · prototype

```
UE_API bool UGroomComponent::RequiresGameThreadEndOfFrameRecreate() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650930)

<a id="sym-652774"></a>

## UGroomComponent::CalcBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 157 · prototype

```
UE_API FBoxSphereBounds UGroomComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650879)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-652775"></a>

## UGroomComponent::CreateSceneProxy

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 161 · prototype

```
UE_API FPrimitiveSceneProxy * UGroomComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0651.md#sym-650878)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-652776"></a>

## UGroomComponent::CollectPSOPrecacheData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 162 · prototype

```
UE_API void UGroomComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0651.md#sym-650902)

<a id="sym-652777"></a>

## UGroomComponent::PostLoad

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 166 · prototype

```
UE_API void UGroomComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0651.md#sym-650901)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-652778"></a>

## UGroomComponent::GetGuideStrandsRestResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 170 · prototype

```
UE_API FHairStrandsRestResource * UGroomComponent::GetGuideStrandsRestResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650888)

Комментарий исходника

```
Return the guide hairs rest resources
```

<a id="sym-652779"></a>

## UGroomComponent::GetGuideStrandsDeformedResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 173 · prototype

```
UE_API FHairStrandsDeformedResource * UGroomComponent::GetGuideStrandsDeformedResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650889)

Комментарий исходника

```
Return the guide hairs deformed resources
```

<a id="sym-652780"></a>

## UGroomComponent::GetGuideStrandsRestRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 176 · prototype

```
UE_API FHairStrandsRestRootResource * UGroomComponent::GetGuideStrandsRestRootResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650890)

Комментарий исходника

```
Return the guide hairs root resources
```

<a id="sym-652781"></a>

## UGroomComponent::GetGuideStrandsDeformedRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 177 · prototype

```
UE_API FHairStrandsDeformedRootResource * UGroomComponent::GetGuideStrandsDeformedRootResource(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650891)

<a id="sym-652782"></a>

## UGroomComponent::CheckForErrors

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 180 · prototype

```
UE_API void UGroomComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0651.md#sym-650937)

<a id="sym-652783"></a>

## UGroomComponent::PreEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 181 · prototype

```
UE_API void UGroomComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0651.md#sym-650933)

<a id="sym-652784"></a>

## UGroomComponent::PostEditChangeProperty

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 182 · prototype

```
UE_API void UGroomComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650934)

<a id="sym-652785"></a>

## UGroomComponent::CanEditChange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 183 · prototype

```
UE_API bool UGroomComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650935)

<a id="sym-652786"></a>

## UGroomComponent::ValidateMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 184 · prototype

```
UE_API void UGroomComponent::ValidateMaterials(bool bMapCheck) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650936)

<a id="sym-652787"></a>

## UGroomComponent::Invalidate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 185 · prototype

```
UE_API void UGroomComponent::Invalidate()
```

[Разбор связанной реализации](symbols-0651.md#sym-650903)

<a id="sym-652788"></a>

## UGroomComponent::InvalidateAndRecreate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 186 · prototype

```
UE_API void UGroomComponent::InvalidateAndRecreate()
```

[Разбор связанной реализации](symbols-0651.md#sym-650904)

<a id="sym-652789"></a>

## UGroomComponent::PreFeatureLevelChange

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 188 · prototype

```
UE_API void UGroomComponent::PreFeatureLevelChange(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650938)

<a id="sym-652790"></a>

## UGroomComponent::HandlePlatformPreviewChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 190 · prototype

```
UE_API void UGroomComponent::HandlePlatformPreviewChanged(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650939)

<a id="sym-652791"></a>

## UGroomComponent::HandleFeatureLevelChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 192 · prototype

```
UE_API void UGroomComponent::HandleFeatureLevelChanged(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0651.md#sym-650940)

<a id="sym-652792"></a>

## UGroomComponent::HandlePlatformPreviewChanged

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 193 · prototype

```
UE_API void UGroomComponent::HandlePlatformPreviewChanged(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0651.md#sym-650941)

<a id="sym-652793"></a>

## UGroomComponent::PostCompilation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 196 · prototype

```
UE_API void UGroomComponent::PostCompilation()
```

[Разбор связанной реализации](symbols-0651.md#sym-650846)

<a id="sym-652794"></a>

## UGroomComponent::IsCompiling

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 199 · prototype

```
UE_API bool UGroomComponent::IsCompiling() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650845)

Комментарий исходника

```
~ Begin IInterface_AsyncCompilation Interface.
```

<a id="sym-652795"></a>

## UGroomComponent::SetGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 204 · prototype

```
UE_API void UGroomComponent::SetGroomAsset(UGroomAsset * Asset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650847)

Комментарий исходника

```
Accessor function for changing Groom asset from blueprint/sequencer
```

<a id="sym-652796"></a>

## UGroomComponent::SetBindingAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 208 · prototype

```
UE_API void UGroomComponent::SetBindingAsset(UGroomBindingAsset * InBinding)
```

[Разбор связанной реализации](symbols-0651.md#sym-650871)

Комментарий исходника

```
Accessor function for changing Groom binding asset from blueprint/sequencer
```

<a id="sym-652797"></a>

## UGroomComponent::SetPhysicsAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 212 · prototype

```
UE_API void UGroomComponent::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650872)

Комментарий исходника

```
Accessor function for changing Groom physics asset from blueprint/sequencer
```

<a id="sym-652798"></a>

## UGroomComponent::SetMeshDeformer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 216 · prototype

```
UE_API void UGroomComponent::SetMeshDeformer(UMeshDeformer * InMeshDeformer)
```

[Разбор связанной реализации](symbols-0651.md#sym-650931)

Комментарий исходника

```
Change the MeshDeformer that is used for this Component.
```

<a id="sym-652799"></a>

## UGroomComponent::AddCollisionComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 220 · prototype

```
UE_API void UGroomComponent::AddCollisionComponent(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0651.md#sym-650873)

Комментарий исходника

```
Add a skeletal mesh to the collision components
```

<a id="sym-652800"></a>

## UGroomComponent::ResetCollisionComponents

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 224 · prototype

```
UE_API void UGroomComponent::ResetCollisionComponents()
```

[Разбор связанной реализации](symbols-0651.md#sym-650874)

Комментарий исходника

```
Reset the collision components
```

<a id="sym-652801"></a>

## UGroomComponent::SetEnableSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 228 · prototype

```
UE_API void UGroomComponent::SetEnableSimulation(bool bInEnableSimulation)
```

[Разбор связанной реализации](symbols-0651.md#sym-650875)

Комментарий исходника

```
Accessor function for changing the enable simulation flag from blueprint/sequencer
```

<a id="sym-652802"></a>

## UGroomComponent::ResetSimulation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 232 · prototype

```
UE_API void UGroomComponent::ResetSimulation()
```

[Разбор связанной реализации](symbols-0651.md#sym-650876)

Комментарий исходника

```
Reset the simulation, if enabled
```

<a id="sym-652803"></a>

## UGroomComponent::GetNiagaraComponent

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 236 · function

```
UNiagaraComponent * UGroomComponent::GetNiagaraComponent(const int32 GroupIndex)
```

AST · строки 236–236

```
236 Возвращает NiagaraComponents.IsValidIndex(GroupIndex) ? NiagaraComponents[GroupIndex] : nullptr
```

<a id="sym-652804"></a>

## UGroomComponent::SetHairLengthScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 240 · prototype

```
UE_API void UGroomComponent::SetHairLengthScale(float Scale)
```

[Разбор связанной реализации](symbols-0651.md#sym-650855)

Комментарий исходника

```
Accessor function for changing hair length scale from blueprint/sequencer
```

<a id="sym-652805"></a>

## UGroomComponent::SetHairLengthScaleEnable

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 243 · prototype

```
UE_API void UGroomComponent::SetHairLengthScaleEnable(bool bEnable)
```

[Разбор связанной реализации](symbols-0651.md#sym-650856)

<a id="sym-652806"></a>

## UGroomComponent::GetIsHairLengthScaleEnabled

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 246 · prototype

```
UE_API bool UGroomComponent::GetIsHairLengthScaleEnabled()
```

[Разбор связанной реализации](symbols-0651.md#sym-650857)

<a id="sym-652807"></a>

## UGroomComponent::SetStableRasterization

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 248 · prototype

```
UE_API void UGroomComponent::SetStableRasterization(bool bEnable)
```

[Разбор связанной реализации](symbols-0651.md#sym-650850)

<a id="sym-652808"></a>

## UGroomComponent::SetGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 249 · prototype

```
UE_API void UGroomComponent::SetGroomAsset(UGroomAsset * Asset,UGroomBindingAsset * InBinding,const bool bUpdateSimulation=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650848)

<a id="sym-652809"></a>

## UGroomComponent::SetHairRootScale

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 250 · prototype

```
UE_API void UGroomComponent::SetHairRootScale(float Scale)
```

[Разбор связанной реализации](symbols-0651.md#sym-650851)

<a id="sym-652810"></a>

## UGroomComponent::SetHairWidth

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 251 · prototype

```
UE_API void UGroomComponent::SetHairWidth(float HairWidth)
```

[Разбор связанной реализации](symbols-0651.md#sym-650852)

<a id="sym-652811"></a>

## UGroomComponent::SetScatterSceneLighting

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 252 · prototype

```
UE_API void UGroomComponent::SetScatterSceneLighting(bool Enable)
```

[Разбор связанной реализации](symbols-0651.md#sym-650853)

<a id="sym-652812"></a>

## UGroomComponent::SetBinding

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 253 · prototype

```
UE_API void UGroomComponent::SetBinding(UGroomBindingAsset * InBinding)
```

[Разбор связанной реализации](symbols-0651.md#sym-650870)

<a id="sym-652813"></a>

## UGroomComponent::SetUseCards

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 254 · prototype

```
UE_API void UGroomComponent::SetUseCards(bool InbUseCards)
```

[Разбор связанной реализации](symbols-0651.md#sym-650854)

<a id="sym-652814"></a>

## UGroomComponent::SetValidation

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 255 · function

```
void UGroomComponent::SetValidation(bool bEnable)
```

Выполняет присваивание bValidationEnable из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–255

```
255 Записывает в bValidationEnable значение bEnable
```

<a id="sym-652815"></a>

## UGroomComponent::GetDesiredSyncLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 258 · prototype

```
UE_API int32 UGroomComponent::GetDesiredSyncLOD() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650863)

Комментарий исходника

```
~ Begin ILODSyncInterface Interface.
```

<a id="sym-652816"></a>

## UGroomComponent::GetBestAvailableLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 259 · prototype

```
UE_API int32 UGroomComponent::GetBestAvailableLOD() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650864)

<a id="sym-652817"></a>

## UGroomComponent::SetForceStreamedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 260 · prototype

```
UE_API void UGroomComponent::SetForceStreamedLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650865)

<a id="sym-652818"></a>

## UGroomComponent::SetForceRenderedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 261 · prototype

```
UE_API void UGroomComponent::SetForceRenderedLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650866)

<a id="sym-652819"></a>

## UGroomComponent::GetNumSyncLODs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 262 · prototype

```
UE_API int32 UGroomComponent::GetNumSyncLODs() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650867)

<a id="sym-652820"></a>

## UGroomComponent::GetForceStreamedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 263 · prototype

```
UE_API int32 UGroomComponent::GetForceStreamedLOD() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650868)

<a id="sym-652821"></a>

## UGroomComponent::GetForceRenderedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 264 · prototype

```
UE_API int32 UGroomComponent::GetForceRenderedLOD() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650869)

<a id="sym-652822"></a>

## UGroomComponent::GetNumLODs

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 267 · prototype

```
UE_API int32 UGroomComponent::GetNumLODs() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650861)

<a id="sym-652823"></a>

## UGroomComponent::GetForcedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 268 · prototype

```
UE_API int32 UGroomComponent::GetForcedLOD() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650862)

<a id="sym-652824"></a>

## UGroomComponent::SetForcedLOD

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 269 · prototype

```
UE_API void UGroomComponent::SetForcedLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0651.md#sym-650859)

<a id="sym-652825"></a>

## UGroomComponent::GetGroupCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 280 · function

```
uint32 UGroomComponent::GetGroupCount() const
```

Возвращает результат HairGroupInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает HairGroupInstances.Num()
```

<a id="sym-652826"></a>

## UGroomComponent::GetGroupInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 281 · function

```
FHairGroupInstance * UGroomComponent::GetGroupInstance(int32 Index)
```

AST · строки 281–281

```
281 Возвращает Index >= 0 && Index < HairGroupInstances.Num() ? HairGroupInstances[Index] : nullptr
```

<a id="sym-652827"></a>

## UGroomComponent::GetGroupInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 282 · function

```
const FHairGroupInstance * UGroomComponent::GetGroupInstance(int32 Index) const
```

AST · строки 282–282

```
282 Возвращает Index >= 0 && Index < HairGroupInstances.Num() ? HairGroupInstances[Index] : nullptr
```

<a id="sym-652828"></a>

## UGroomComponent::ContainsGroupInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 283 · function

```
bool UGroomComponent::ContainsGroupInstance(FHairGroupInstance * Instance) const
```

Возвращает результат HairGroupInstances.Contains с аргументами Instance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает HairGroupInstances.Contains(Instance)
```

<a id="sym-652829"></a>

## UGroomComponent::GetMaterialGeometryType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 286 · prototype

```
UE_API EHairGeometryType UGroomComponent::GetMaterialGeometryType(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650886)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-652830"></a>

## UGroomComponent::GetMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 287 · prototype

```
UE_API UMaterialInterface * UGroomComponent::GetMaterial(int32 ElementIndex,EHairGeometryType GeometryType,bool bUseDefaultIfIncompatible) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650885)

<a id="sym-652831"></a>

## UGroomComponent::GetMaterial

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 288 · prototype

```
UE_API UMaterialInterface * UGroomComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650887)

<a id="sym-652832"></a>

## UGroomComponent::GetMaterialIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 289 · prototype

```
UE_API int32 UGroomComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650881)

<a id="sym-652833"></a>

## UGroomComponent::GetMaterialSlotNames

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 290 · prototype

```
UE_API TArray<FName> UGroomComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650883)

<a id="sym-652834"></a>

## UGroomComponent::IsMaterialSlotNameValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 291 · prototype

```
UE_API bool UGroomComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650882)

<a id="sym-652835"></a>

## UGroomComponent::GetUsedMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 292 · prototype

```
UE_API void UGroomComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650932)

<a id="sym-652836"></a>

## UGroomComponent::GetNumMaterials

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 293 · prototype

```
UE_API int32 UGroomComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650884)

<a id="sym-652837"></a>

## UGroomComponent::SetPreviewMode

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 298 · function

```
void UGroomComponent::SetPreviewMode(bool bValue)
```

Выполняет присваивание bPreviewMode из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–298

```
298 Записывает в bPreviewMode значение bValue
```

<a id="sym-652838"></a>

## UGroomComponent::GetGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 302 · function

```
UGroomCache * UGroomComponent::GetGroomCache() const
```

AST · строки 302–302

```
302 Возвращает GroomCache
```

<a id="sym-652839"></a>

## UGroomComponent::SetGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 306 · prototype

```
UE_API void UGroomComponent::SetGroomCache(UGroomCache * InGroomCache)
```

[Разбор связанной реализации](symbols-0651.md#sym-650914)

Комментарий исходника

```
Accessor function for changing GroomCache asset from blueprint/sequencer
```

<a id="sym-652840"></a>

## UGroomComponent::GetGroomCacheDuration

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 308 · prototype

```
UE_API float UGroomComponent::GetGroomCacheDuration() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650915)

<a id="sym-652841"></a>

## UGroomComponent::SetManualTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 310 · prototype

```
UE_API void UGroomComponent::SetManualTick(bool bInManualTick)
```

[Разбор связанной реализации](symbols-0651.md#sym-650916)

<a id="sym-652842"></a>

## UGroomComponent::GetManualTick

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 311 · prototype

```
UE_API bool UGroomComponent::GetManualTick() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650917)

<a id="sym-652843"></a>

## UGroomComponent::TickAtThisTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 312 · prototype

```
UE_API void UGroomComponent::TickAtThisTime(const float Time,bool bInIsRunning,bool bInBackwards,bool bInIsLooping)
```

[Разбор связанной реализации](symbols-0651.md#sym-650920)

<a id="sym-652844"></a>

## UGroomComponent::ResetAnimationTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 314 · prototype

```
UE_API void UGroomComponent::ResetAnimationTime()
```

[Разбор связанной реализации](symbols-0651.md#sym-650918)

<a id="sym-652845"></a>

## UGroomComponent::GetAnimationTime

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 315 · prototype

```
UE_API float UGroomComponent::GetAnimationTime() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650919)

<a id="sym-652846"></a>

## UGroomComponent::IsLooping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 316 · function

```
bool UGroomComponent::IsLooping() const
```

AST · строки 316–316

```
316 Возвращает bLooping
```

<a id="sym-652847"></a>

## UGroomComponent::SetGroomSolver

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 319 · function

```
void UGroomComponent::SetGroomSolver(UMeshComponent * InGroomSolver)
```

Выполняет присваивание GroomSolver из InGroomSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–319

```
319 Записывает в GroomSolver значение InGroomSolver
```

<a id="sym-652848"></a>

## UGroomComponent::GetGroomSolver

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 322 · function

```
UMeshComponent * UGroomComponent::GetGroomSolver() const
```

Возвращает результат GroomSolver.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает GroomSolver.Get()
```

<a id="sym-652849"></a>

## UGroomComponent::BuildSimulationTransform

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 325 · prototype

```
UE_API void UGroomComponent::BuildSimulationTransform(FTransform & SimulationTransform) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650922)

Комментарий исходника

```
Build the local simulation transform that could be used in strands simulation
```

<a id="sym-652850"></a>

## UGroomComponent::BuildAndCollect

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 328 · prototype

```
UE_API UPhysicsAsset * UGroomComponent::BuildAndCollect(FTransform & BoneTransform,TArray<TWeakObjectPtr<USkeletalMeshComponent>> & SourceComponents,TArray<TWeakObjectPtr<UPhysicsAsset>> & PhysicsAssets) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650923)

Комментарий исходника

```
~ Begin INiagaraPhysicsAssetDICollectorInterface Interface
```

<a id="sym-652851"></a>

## UGroomComponent::InitIfDependenciesReady

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 332 · prototype

```
void UGroomComponent::InitIfDependenciesReady(const bool bUpdateSimulation=true)
```

[Разбор связанной реализации](symbols-0651.md#sym-650849)

<a id="sym-652852"></a>

## UGroomComponent::UpdateGroomCache

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 333 · prototype

```
void UGroomComponent::UpdateGroomCache(float Time)
```

[Разбор связанной реализации](symbols-0651.md#sym-650912)

<a id="sym-652853"></a>

## UGroomComponent::CheckHairStrandsUsage

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 361 · prototype

```
void UGroomComponent::CheckHairStrandsUsage(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0651.md#sym-650880)

<a id="sym-652854"></a>

## UGroomComponent::DeleteDeferredHairGroupInstances

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 362 · prototype

```
void UGroomComponent::DeleteDeferredHairGroupInstances()
```

Реализация для этой записи пока не установлена.

<a id="sym-652855"></a>

## UGroomComponent::InitResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 381 · prototype

```
void UGroomComponent::InitResources(bool bIsBindingReloading=false)
```

[Разбор связанной реализации](symbols-0651.md#sym-650899)

<a id="sym-652856"></a>

## UGroomComponent::ReleaseResources

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 382 · prototype

```
void UGroomComponent::ReleaseResources()
```

[Разбор связанной реализации](symbols-0651.md#sym-650900)

<a id="sym-652857"></a>

## FGroomComponentRecreateRenderStateContext::FGroomComponentRecreateRenderStateContext

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 398 · prototype

```
UE_API FGroomComponentRecreateRenderStateContext::FGroomComponentRecreateRenderStateContext(UGroomAsset * GroomAsset)
```

[Разбор связанной реализации](symbols-0651.md#sym-650948)

<a id="sym-652858"></a>

## FGroomComponentRecreateRenderStateContext::~FGroomComponentRecreateRenderStateContext

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 399 · prototype

```
UE_API FGroomComponentRecreateRenderStateContext::~FGroomComponentRecreateRenderStateContext()
```

[Разбор связанной реализации](symbols-0651.md#sym-650949)

<a id="sym-652859"></a>

## GetHairGroupDebugColor

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 406 · prototype

```
const FLinearColor GetHairGroupDebugColor(int32 GroupIt)
```

[Разбор связанной реализации](symbols-0651.md#sym-650787)

Комментарий исходника

```
Return the debug color of an hair group
```

<a id="sym-652860"></a>

## FGroomComponentMemoryStats::Get

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 417 · prototype

```
FGroomComponentMemoryStats FGroomComponentMemoryStats::Get(const FHairGroupInstance * In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650950)

<a id="sym-652861"></a>

## FGroomComponentMemoryStats::Accumulate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 418 · prototype

```
void FGroomComponentMemoryStats::Accumulate(const FGroomComponentMemoryStats & In)
```

[Разбор связанной реализации](symbols-0651.md#sym-650951)

<a id="sym-652862"></a>

## FGroomComponentMemoryStats::GetTotalSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomComponent.h, строка 419 · prototype

```
uint32 FGroomComponentMemoryStats::GetTotalSize() const
```

[Разбор связанной реализации](symbols-0651.md#sym-650952)

<a id="sym-652863"></a>

## FGroomDeformerBuilder::CreateSkeletalMesh

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomDeformerBuilder.h, строка 13 · prototype

```
USkeletalMesh * FGroomDeformerBuilder::CreateSkeletalMesh(UGroomAsset * GroomAsset)
```

[Разбор связанной реализации](symbols-0652.md#sym-651023)

Комментарий исходника

```
Create skeletal mesh bones+physics asset from groom asset guides
```

<a id="sym-652864"></a>

## FHairGroupDesc::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomDesc.h, строка 15 · prototype

```
FHairGroupDesc::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652865"></a>

## ConvertFromGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomEdit.h, строка 95 · prototype

```
void ConvertFromGroomAsset(UGroomAsset * In,FEditableGroom * Out,const bool bAllowCurveReordering=true,const bool bApplyDecimation=true,const bool bAllowAddEndControlPoint=true)
```

[Разбор связанной реализации](symbols-0652.md#sym-651028)

Комментарий исходника

```
Convert a groom asset into an editable groom asset
```

<a id="sym-652866"></a>

## ConvertToGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomEdit.h, строка 100 · prototype

```
void ConvertToGroomAsset(UGroomAsset * Out,const FEditableGroom * In,uint32 Operations)
```

[Разбор связанной реализации](symbols-0652.md#sym-651029)

Комментарий исходника

```
Convert an editable groom asset into a groom asset
The 'operations' flag indicates what type of modifications have been done onto the editable groom.
This helps to drive the update mechanism.
```

<a id="sym-652867"></a>

## FGroomHairGroupPreview::GENERATED_USTRUCT_BODY

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 32 · prototype

```
FGroomHairGroupPreview::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-652868"></a>

## UGroomHairGroupsMapping::GetNewGroupName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 90 · function

```
FName UGroomHairGroupsMapping::GetNewGroupName(int32 In)
```

AST · строки 90–90

```
90 Возвращает NewGroupNames.IsValidIndex(In) ? NewGroupNames[In] : FName()
```

<a id="sym-652869"></a>

## UGroomHairGroupsMapping::GetOldGroupName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 91 · function

```
FName UGroomHairGroupsMapping::GetOldGroupName(int32 In)
```

AST · строки 91–91

```
91 Возвращает OldGroupNames.IsValidIndex(In) ? OldGroupNames[In] : FName()
```

<a id="sym-652870"></a>

## UGroomHairGroupsMapping::GetOldGroupNames

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 93 · prototype

```
UE_API const TArray<TSharedPtr<FString>> & UGroomHairGroupsMapping::GetOldGroupNames()
```

[Разбор связанной реализации](symbols-0652.md#sym-651041)

<a id="sym-652871"></a>

## UGroomHairGroupsMapping::HasValidMapping

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 95 · prototype

```
UE_API bool UGroomHairGroupsMapping::HasValidMapping() const
```

[Разбор связанной реализации](symbols-0652.md#sym-651042)

<a id="sym-652872"></a>

## UGroomHairGroupsMapping::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 96 · function

```
bool UGroomHairGroupsMapping::IsValid() const
```

AST · строки 96–96

```
96 Возвращает OldToNewGroupIndexMapping.Num() > 0
```

<a id="sym-652873"></a>

## UGroomHairGroupsMapping::SetIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 97 · prototype

```
UE_API void UGroomHairGroupsMapping::SetIndex(int32 NewIndex,int32 OldIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651045)

<a id="sym-652874"></a>

## UGroomHairGroupsMapping::Map

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 102 · prototype

```
UE_API void UGroomHairGroupsMapping::Map(const FHairDescriptionGroups & OldGroup,const FHairDescriptionGroups & NewGroup)
```

[Разбор связанной реализации](symbols-0652.md#sym-651043)

Комментарий исходника

```
Initialize UGroomHairGroupsMapping by mapping OldGroup onto NewGroup
```

<a id="sym-652875"></a>

## UGroomHairGroupsMapping::RemapHairDescriptionGroups

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 105 · prototype

```
UE_API void UGroomHairGroupsMapping::RemapHairDescriptionGroups(const FHairDescriptionGroups & SrcGroups,const FHairDescriptionGroups & DstGroups,TArray<int32> & Out)
```

[Разбор связанной реализации](symbols-0652.md#sym-651044)

Комментарий исходника

```
Recreate a mapping from SrcGroups to DstGroups
```

<a id="sym-652876"></a>

## CreateGroomImportOptions

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomImportOptions.h, строка 108 · prototype

```
UE_API UGroomImportOptions * CreateGroomImportOptions(const FHairDescriptionGroups & GroupsDescription,const TArray<FHairGroupsInterpolation> & BuildSettings)
```

[Разбор связанной реализации](symbols-0652.md#sym-651046)

<a id="sym-652877"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 79 · prototype

```
ENUM_CLASS_FLAGS(EHairViewRayTracingMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-652878"></a>

## FHairGroupInstance::~FHairGroupInstance

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 84 · prototype

```
UE_API FHairGroupInstance::~FHairGroupInstance()
```

[Разбор связанной реализации](symbols-0651.md#sym-650786)

<a id="sym-652879"></a>

## FHairGroupInstance::FGuides::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 90 · function

```
const FHairStrandsBulkData & FHairGroupInstance::FGuides::GetData() const
```

Границы Ctags · строки 90–90

```
90 Возвращает RestResource->BulkData
```

<a id="sym-652880"></a>

## FHairGroupInstance::FGuides::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 92 · function

```
bool FHairGroupInstance::FGuides::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 92–92

```
92 Возвращает RestResource != nullptr
```

<a id="sym-652881"></a>

## FHairGroupInstance::FGuides::NeedsGuides

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 93 · function

```
bool FHairGroupInstance::FGuides::NeedsGuides() const
```

AST · строки 93–93

```
93 Возвращает IsValid() && (bIsSimulationEnable || bIsDeformationEnable || bHasGlobalInterpolation || bIsSimulationCacheEnable)
```

<a id="sym-652882"></a>

## FHairGroupInstance::FGuides::HasValidRootData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 94 · function

```
bool FHairGroupInstance::FGuides::HasValidRootData() const
```

AST · строки 94–94

```
94 Возвращает RestRootResource != nullptr && DeformedRootResource != nullptr
```

<a id="sym-652883"></a>

## FHairGroupInstance::FStrands::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 116 · function

```
const FHairStrandsBulkData & FHairGroupInstance::FStrands::GetData() const
```

Границы Ctags · строки 116–116

```
116 Возвращает RestResource->BulkData
```

<a id="sym-652884"></a>

## FHairGroupInstance::FStrands::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 118 · function

```
bool FHairGroupInstance::FStrands::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 118–118

```
118 Возвращает RestResource != nullptr
```

<a id="sym-652885"></a>

## FHairGroupInstance::FStrands::HasValidRootData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 119 · function

```
bool FHairGroupInstance::FStrands::HasValidRootData() const
```

AST · строки 119–119

```
119 Возвращает RestRootResource != nullptr && DeformedRootResource != nullptr
```

<a id="sym-652886"></a>

## FHairGroupInstance::FCards::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 166 · function

```
bool FHairGroupInstance::FCards::IsValid() const
```

AST · строки 166–166

```
166 Перебор — for (const FLOD& LOD: LODs)
166   Если (LOD.IsValid())
166     Возвращает true
166 Возвращает false
```

<a id="sym-652887"></a>

## FHairGroupInstance::FCards::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 167 · function

```
bool FHairGroupInstance::FCards::IsValid(int32 LODIndex) const
```

AST · строки 167–167

```
167 Возвращает LODIndex >= 0 && LODIndex < LODs.Num() && LODs[LODIndex].RestResource != nullptr
```

<a id="sym-652888"></a>

## FHairGroupInstance::FCards::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 170 · function

```
bool FHairGroupInstance::FCards::FLOD::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 170–170

```
170 Возвращает RestResource != nullptr
```

<a id="sym-652889"></a>

## FHairGroupInstance::FCards::FLOD::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 171 · function

```
const FHairCardsBulkData & FHairGroupInstance::FCards::FLOD::GetData() const
```

Границы Ctags · строки 171–171

```
171 Возвращает RestResource->BulkData
```

<a id="sym-652890"></a>

## FHairGroupInstance::FCards::FLOD::FGuides::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 184 · function

```
bool FHairGroupInstance::FCards::FLOD::FGuides::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 184–184

```
184 Возвращает RestResource != nullptr
```

<a id="sym-652891"></a>

## FHairGroupInstance::FCards::FLOD::FGuides::HasValidRootData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 185 · function

```
bool FHairGroupInstance::FCards::FLOD::FGuides::HasValidRootData() const
```

AST · строки 185–185

```
185 Возвращает RestRootResource != nullptr && DeformedRootResource != nullptr
```

<a id="sym-652892"></a>

## FHairGroupInstance::FCards::FLOD::FGuides::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 186 · function

```
const FHairStrandsBulkData & FHairGroupInstance::FCards::FLOD::FGuides::GetData() const
```

Границы Ctags · строки 186–186

```
186 Возвращает RestResource->BulkData
```

<a id="sym-652893"></a>

## FHairGroupInstance::FCards::FLOD::GetVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 206 · function

```
FHairCardsVertexFactory * FHairGroupInstance::FCards::FLOD::GetVertexFactory() const
```

AST · строки 206–209

```
208 Возвращает VertexFactory
```

<a id="sym-652894"></a>

## FHairGroupInstance::FCards::FLOD::InitVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 210 · prototype

```
void FHairGroupInstance::FCards::FLOD::InitVertexFactory()
```

[Разбор связанной реализации](symbols-0652.md#sym-651068)

<a id="sym-652895"></a>

## FHairGroupInstance::FMeshes::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 220 · function

```
bool FHairGroupInstance::FMeshes::IsValid() const
```

AST · строки 220–220

```
220 Перебор — for (const FLOD& LOD : LODs)
220   Если (LOD.IsValid())
220     Возвращает true
220 Возвращает false
```

<a id="sym-652896"></a>

## FHairGroupInstance::FMeshes::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 221 · function

```
bool FHairGroupInstance::FMeshes::IsValid(int32 LODIndex) const
```

AST · строки 221–221

```
221 Возвращает LODIndex >= 0 && LODIndex < LODs.Num() && LODs[LODIndex].RestResource != nullptr
```

<a id="sym-652897"></a>

## FHairGroupInstance::FMeshes::FLOD::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 224 · function

```
bool FHairGroupInstance::FMeshes::FLOD::IsValid() const
```

Результат определяет оператор != для левого операнда RestResource и правого операнда nullptr.

AST · строки 224–224

```
224 Возвращает RestResource != nullptr
```

<a id="sym-652898"></a>

## FHairGroupInstance::FMeshes::FLOD::GetData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 225 · function

```
const FHairMeshesBulkData & FHairGroupInstance::FMeshes::FLOD::GetData() const
```

Границы Ctags · строки 225–225

```
225 Возвращает RestResource->BulkData
```

<a id="sym-652899"></a>

## FHairGroupInstance::FMeshes::FLOD::GetVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 237 · function

```
FHairCardsVertexFactory * FHairGroupInstance::FMeshes::FLOD::GetVertexFactory() const
```

AST · строки 237–240

```
239 Возвращает VertexFactory
```

<a id="sym-652900"></a>

## FHairGroupInstance::FMeshes::FLOD::InitVertexFactory

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 241 · prototype

```
void FHairGroupInstance::FMeshes::FLOD::InitVertexFactory()
```

[Разбор связанной реализации](symbols-0652.md#sym-651069)

<a id="sym-652901"></a>

## FHairGroupInstance::IsValid

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 298 · function

```
bool FHairGroupInstance::IsValid() const
```

AST · строки 298–301

```
300 Возвращает Meshes.IsValid() || Cards.IsValid() || Strands.IsValid()
```

<a id="sym-652902"></a>

## FHairGroupInstance::GetBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 303 · function

```
const FBoxSphereBounds & FHairGroupInstance::GetBounds() const
```

Возвращает результат Debug.Proxy->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 303–303

```
303 Возвращает Debug.Proxy->GetBounds()
```

<a id="sym-652903"></a>

## FHairGroupInstance::GetLocalBounds

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 304 · function

```
const FBoxSphereBounds & FHairGroupInstance::GetLocalBounds() const
```

Возвращает результат Debug.Proxy->GetLocalBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–304

```
304 Возвращает Debug.Proxy->GetLocalBounds()
```

<a id="sym-652904"></a>

## FHairGroupInstance::GetHairData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 305 · function

```
const FHairGroupPublicData * FHairGroupInstance::GetHairData() const
```

AST · строки 305–305

```
305 Возвращает HairGroupPublicData
```

<a id="sym-652905"></a>

## FHairGroupInstance::GetHairGeometry

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 306 · function

```
const EHairGeometryType FHairGroupInstance::GetHairGeometry() const
```

AST · строки 306–306

```
306 Возвращает GeometryType
```

<a id="sym-652906"></a>

## FHairGroupInstance::GetRestLocalToWorld

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 309 · function

```
const FTransform & FHairGroupInstance::GetRestLocalToWorld() const
```

Границы Ctags · строки 309–313

```
311 Возвращает (BindingType == EHairBindingType::Skinning) ? Debug.SkinningRestLocalToWorld: Debug.RigidRestLocalToWorld
```

<a id="sym-652907"></a>

## FHairGroupInstance::GetCurrentLocalToWorld

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 316 · function

```
const FTransform & FHairGroupInstance::GetCurrentLocalToWorld() const
```

Границы Ctags · строки 316–320

```
318 Возвращает (BindingType == EHairBindingType::Skinning) ? Debug.SkinningCurrentLocalToWorld: Debug.RigidCurrentLocalToWorld
```

<a id="sym-652908"></a>

## FHairGroupInstance::GetPreviousLocalToWorld

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 323 · function

```
const FTransform & FHairGroupInstance::GetPreviousLocalToWorld() const
```

Границы Ctags · строки 323–327

```
325 Возвращает (BindingType == EHairBindingType::Skinning) ? Debug.SkinningPreviousLocalToWorld : Debug.RigidPreviousLocalToWorld
```

<a id="sym-652909"></a>

## FHairGroupInstance::GetHairStandsUniformShaderParameters

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomInstance.h, строка 329 · prototype

```
UE_API FHairStrandsVertexFactoryUniformShaderParameters FHairGroupInstance::GetHairStandsUniformShaderParameters(EGroomViewMode ViewMode) const
```

[Разбор связанной реализации](symbols-0652.md#sym-651727)

<a id="sym-652910"></a>

## UGroomPluginSettings::UGroomPluginSettings

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomPluginSettings.h, строка 20 · prototype

```
UE_API UGroomPluginSettings::UGroomPluginSettings()
```

[Разбор связанной реализации](symbols-0652.md#sym-651130)

<a id="sym-652911"></a>

## FGroomRBFDeformer::GetRBFDeformedGroomAsset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomRBFDeformer.h, строка 32 · prototype

```
UE_API void FGroomRBFDeformer::GetRBFDeformedGroomAsset(const UGroomAsset * InGroomAsset,const UGroomBindingAsset * BindingAsset,FTextureSource * MaskTextureSource,const float MaskScale,UGroomAsset * OutGroomAsset,const ITargetPlatform * TargetPlatform=nullptr,bool bShouldBuildStaticMeshes=true)
```

[Разбор связанной реализации](symbols-0652.md#sym-651148)

Комментарий исходника

```
Return a new GroomAsset with the RBF deformation from the BindingAsset baked into it

If bShouldBuildStaticMeshes is true, this function will ensure the static meshes owned by
the groom are built after being modified. In this case, GetRBFDeformedGroomAsset can only be
called from the Game Thread.

If bShouldBuildStaticMeshes is false, GetRBFDeformedGroomAsset may be called from a
background thread, but the caller must:

1.	Call ConditionalPostLoad and PreEditChange on each ImportedMesh returned by both
GetHairGroupsCards and GetHairGroupsMeshes *before* calling GetRBFDeformedGroomAsset.

2.	Call UStaticMesh::BatchBuild and MarkPackageDirty on the same ImportedMeshes *after*
calling GetRBFDeformedGroomAsset to begin async building of the meshes.

To block until the async build is finished (if necessary), call
FStaticMeshCompilingManager::Get().FinishAllCompilation().
```

<a id="sym-652912"></a>

## FGroomRBFDeformer::GetEntryCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomRBFDeformer.h, строка 41 · prototype

```
UE_API uint32 FGroomRBFDeformer::GetEntryCount(uint32 InSampleCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651150)

<a id="sym-652913"></a>

## FGroomRBFDeformer::GetWeightCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomRBFDeformer.h, строка 42 · prototype

```
UE_API uint32 FGroomRBFDeformer::GetWeightCount(uint32 InSampleCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651151)

<a id="sym-652914"></a>

## GetBufferTotalNumBytes

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 22 · function

```
uint32 GetBufferTotalNumBytes(const FRDGExternalBuffer & In)
```

AST · строки 22–25

```
24 Возвращает In.Buffer ? In.Buffer->GetSize() : 0
```

<a id="sym-652915"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 44 · prototype

```
FHairResourceName::FHairResourceName()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-652916"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 46 · function

```
FHairResourceName::FHairResourceName(const FName & In)
```

AST · строки 46–46

```
46 Инициализирует — : AssetName(In)
46 Пустое тело функции.
```

<a id="sym-652917"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 47 · function

```
FHairResourceName::FHairResourceName(const FName & In,int32 InGroupIndex)
```

AST · строки 47–47

```
47 Инициализирует — : AssetName(In), GroupIndex(InGroupIndex)
47 Пустое тело функции.
```

<a id="sym-652918"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 48 · function

```
FHairResourceName::FHairResourceName(const FName & In,int32 InGroupIndex,int32 InLODIndex)
```

AST · строки 48–48

```
48 Инициализирует — : AssetName(In), GroupIndex(InGroupIndex), InLODIndex(InLODIndex)
48 Пустое тело функции.
```

<a id="sym-652919"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 55 · function

```
FHairResourceName::FHairResourceName(const FName & In)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-652920"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 56 · function

```
FHairResourceName::FHairResourceName(const FName & In,int32 InGroupIndex)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-652921"></a>

## FHairResourceName::FHairResourceName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 57 · function

```
FHairResourceName::FHairResourceName(const FName & In,int32 InGroupIndex,int32 InLODIndex)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-652922"></a>

## EHairResourceStatus::AddAvailableCurve

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 78 · function

```
void EHairResourceStatus::AddAvailableCurve(uint32 In)
```

AST · строки 78–78

```
78 Записывает в AvailableCurveCount значение FMath::Min(AvailableCurveCount, In)
```

<a id="sym-652923"></a>

## EHairResourceStatus::HasStatus

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 79 · function

```
bool EHairResourceStatus::HasStatus(EStatus In) const
```

AST · строки 79–79

```
79 Возвращает !!(static_cast<uint8>(Status) & static_cast<uint8>(In))
```

<a id="sym-652924"></a>

## operator &

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 84 · function

```
EHairResourceStatus operator &(EHairResourceStatus In,EHairResourceStatus::EStatus InStatus)
```

AST · строки 84–84

```
84 Объявляет — EHairResourceStatus Out = In;
84 Записывает в Out.Status значение static_cast<EHairResourceStatus::EStatus>(static_cast<uint8>(Out.Status) & static_cast<uint8>(InStatus))
84 Возвращает Out
```

<a id="sym-652925"></a>

## operator |

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 85 · function

```
EHairResourceStatus operator |(EHairResourceStatus In,EHairResourceStatus::EStatus InStatus)
```

AST · строки 85–85

```
85 Объявляет — EHairResourceStatus Out = In;
85 Записывает в Out.Status значение static_cast<EHairResourceStatus::EStatus>(static_cast<uint8>(Out.Status) | static_cast<uint8>(InStatus))
85 Возвращает Out
```

<a id="sym-652926"></a>

## operator |=

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 86 · function

```
EHairResourceStatus & operator |=(EHairResourceStatus & Out,EHairResourceStatus::EStatus InStatus)
```

Границы Ctags · строки 86–86

```
86 Возвращает Out=Out|InStatus
```

<a id="sym-652927"></a>

## operator !

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 88 · function

```
bool operator !(EHairResourceStatus A)
```

AST · строки 88–88

```
88 Возвращает static_cast<uint8>(A.Status) != 0 && A.AvailableCurveCount > 0
```

<a id="sym-652928"></a>

## GetHairResourceLoadingType

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 90 · prototype

```
EHairResourceLoadingType GetHairResourceLoadingType(EHairGeometryType InGeometryType,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-0652.md#sym-651156)

<a id="sym-652929"></a>

## FHairCommonResource::FHairCommonResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 99 · prototype

```
FHairCommonResource::FHairCommonResource(EHairStrandsAllocationType AllocationType,const FHairResourceName & InResourceName,const FName & InOwnerName,bool bUseRenderGraph=true)
```

[Разбор связанной реализации](symbols-0652.md#sym-651191)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-652930"></a>

## FHairCommonResource::InitRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 102 · prototype

```
void FHairCommonResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0652.md#sym-651192)

Комментарий исходника

```
Init/Release buffers (FRenderResource)
```

<a id="sym-652931"></a>

## FHairCommonResource::ReleaseRHI

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 103 · prototype

```
void FHairCommonResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0652.md#sym-651193)

<a id="sym-652932"></a>

## FHairCommonResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 106 · prototype

```
void FHairCommonResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType)
```

[Разбор связанной реализации](symbols-0652.md#sym-651195)

Комментарий исходника

```
Init/Release buffers (FHairCommonResource)
```

<a id="sym-652933"></a>

## FHairCommonResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 107 · prototype

```
void FHairCommonResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status)
```

[Разбор связанной реализации](symbols-0652.md#sym-651196)

<a id="sym-652934"></a>

## FHairCommonResource::Allocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 108 · prototype

```
void FHairCommonResource::Allocate(FRDGBuilder & GraphBuilder,EHairResourceLoadingType LoadingType,EHairResourceStatus & Status,uint32 InRequestedCurveCount,uint32 InRequestedPointCount,bool bAllowDeallocation=true)
```

[Разбор связанной реализации](symbols-0652.md#sym-651198)

<a id="sym-652935"></a>

## FHairCommonResource::StreamInData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 110 · prototype

```
void FHairCommonResource::StreamInData()
```

[Разбор связанной реализации](symbols-0652.md#sym-651199)

<a id="sym-652936"></a>

## FHairCommonResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 112 · function

```
void FHairCommonResource::InternalAllocate()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-652937"></a>

## FHairCommonResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 113 · function

```
void FHairCommonResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-652938"></a>

## FHairCommonResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 114 · function

```
void FHairCommonResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

Передаёт управление InternalAllocate с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает InternalAllocate(GraphBuilder)
```

<a id="sym-652939"></a>

## FHairCommonResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 115 · function

```
void FHairCommonResource::InternalRelease()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-652940"></a>

## FHairCommonResource::InternalGetOrRequestData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 116 · prototype

```
bool FHairCommonResource::InternalGetOrRequestData(uint32 InRequestedCurveCount,uint32 InRequestedPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651194)

<a id="sym-652941"></a>

## FHairCommonResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 117 · function

```
void FHairCommonResource::InternalResetLoadedSize()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-652942"></a>

## FHairCommonResource::InternalGetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 118 · function

```
FHairStrandsBulkCommon * FHairCommonResource::InternalGetBulkData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-652943"></a>

## FHairStrandsRestResource::FHairStrandsRestResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 140 · prototype

```
FHairStrandsRestResource::FHairStrandsRestResource(FHairStrandsBulkData & InBulkData,EHairStrandsResourcesType CurveType,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651218)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-652944"></a>

## FHairStrandsRestResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 143 · prototype

```
void FHairStrandsRestResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651220)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652945"></a>

## FHairStrandsRestResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 144 · prototype

```
void FHairStrandsRestResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651223)

<a id="sym-652946"></a>

## FHairStrandsRestResource::InternalGetOrRequestData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 145 · prototype

```
bool FHairStrandsRestResource::InternalGetOrRequestData(uint32 InRequestedCurveCount,uint32 InRequestedPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651219)

<a id="sym-652947"></a>

## FHairStrandsRestResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 146 · prototype

```
void FHairStrandsRestResource::InternalResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651224)

<a id="sym-652948"></a>

## FHairStrandsRestResource::InternalGetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 147 · function

```
FHairStrandsBulkCommon * FHairStrandsRestResource::InternalGetBulkData()
```

Применяет унарный оператор & к BulkData и возвращает результат.

AST · строки 147–147

```
147 Возвращает &BulkData
```

<a id="sym-652949"></a>

## FHairStrandsRestResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 150 · function

```
FString FHairStrandsRestResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает TEXT("FHairStrandsResource")
```

<a id="sym-652950"></a>

## FHairStrandsRestResource::GetTangentBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 152 · prototype

```
FRDGExternalBuffer FHairStrandsRestResource::GetTangentBuffer(class FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,uint32 PointCount,uint32 CurveCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651222)

<a id="sym-652951"></a>

## FHairStrandsRestResource::GetPositionOffset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 154 · function

```
FVector FHairStrandsRestResource::GetPositionOffset() const
```

Возвращает результат BulkData.GetPositionOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает BulkData.GetPositionOffset()
```

<a id="sym-652952"></a>

## FHairStrandsRestResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 157 · function

```
uint32 FHairStrandsRestResource::GetResourcesSize() const
```

AST · строки 157–170

```
159 Объявляет — uint32 Total = 0;
160 Обновляет Total операцией += с GetBufferTotalNumBytes(PositionBuffer)
161 Обновляет Total операцией += с GetBufferTotalNumBytes(PositionOffsetBuffer)
162 Обновляет Total операцией += с GetBufferTotalNumBytes(TangentBuffer)
163 Обновляет Total операцией += с GetBufferTotalNumBytes(PointAttributeBuffer)
164 Обновляет Total операцией += с GetBufferTotalNumBytes(CurveAttributeBuffer)
165 Обновляет Total операцией += с GetBufferTotalNumBytes(PointToCurveBuffer)
166 Обновляет Total операцией += с GetBufferTotalNumBytes(CurveBuffer)
167 Обновляет Total операцией += с GetBufferTotalNumBytes(CurveMappingBuffer)
168 Обновляет Total операцией += с GetBufferTotalNumBytes(PointMappingBuffer)
169 Возвращает Total
```

<a id="sym-652953"></a>

## FHairStrandsRestResource::GetPointCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 208 · function

```
uint32 FHairStrandsRestResource::GetPointCount() const
```

Возвращает результат BulkData.GetNumPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает BulkData.GetNumPoints()
```

<a id="sym-652954"></a>

## FHairStrandsRestResource::GetCurveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 209 · function

```
uint32 FHairStrandsRestResource::GetCurveCount() const
```

Возвращает результат BulkData.GetNumCurves без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает BulkData.GetNumCurves()
```

<a id="sym-652955"></a>

## FHairStrandsRestResource::GetSourcePointCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 211 · function

```
uint32 FHairStrandsRestResource::GetSourcePointCount() const
```

Возвращает результат BulkData.GetNumSourcePoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает BulkData.GetNumSourcePoints()
```

<a id="sym-652956"></a>

## FHairStrandsRestResource::GetSourceCurveCount

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 212 · function

```
uint32 FHairStrandsRestResource::GetSourceCurveCount() const
```

Возвращает результат BulkData.GetNumSourceCurves без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает BulkData.GetNumSourceCurves()
```

<a id="sym-652957"></a>

## FHairStrandsDeformedResource::FHairStrandsDeformedResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 223 · prototype

```
FHairStrandsDeformedResource::FHairStrandsDeformedResource(FHairStrandsBulkData & BulkData,EHairStrandsResourcesType CurveType,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651225)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-652958"></a>

## FHairStrandsDeformedResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 226 · prototype

```
void FHairStrandsDeformedResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651226)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652959"></a>

## FHairStrandsDeformedResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 227 · prototype

```
void FHairStrandsDeformedResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651230)

<a id="sym-652960"></a>

## FHairStrandsDeformedResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 230 · function

```
FString FHairStrandsDeformedResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsDeformedResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает TEXT("FHairStrandsDeformedResource")
```

<a id="sym-652961"></a>

## FHairStrandsDeformedResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 233 · function

```
uint32 FHairStrandsDeformedResource::GetResourcesSize() const
```

AST · строки 233–241

```
235 Объявляет — uint32 Total = 0;
236 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[0])
237 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformedPositionBuffer[1])
238 Обновляет Total операцией += с GetBufferTotalNumBytes(TangentBuffer)
239 Обновляет Total операцией += с GetBufferTotalNumBytes(DeformerBuffer)
240 Возвращает Total
```

<a id="sym-652962"></a>

## FHairStrandsDeformedResource::GetIndex

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 282 · function

```
uint32 FHairStrandsDeformedResource::GetIndex(EFrameType T) const
```

AST · строки 282–282

```
282 Возвращает T == EFrameType::Current ? CurrentIndex : 1u - CurrentIndex
```

<a id="sym-652963"></a>

## FHairStrandsDeformedResource::GetBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 283 · function

```
FRDGExternalBuffer & FHairStrandsDeformedResource::GetBuffer(EFrameType T)
```

Границы Ctags · строки 283–283

```
283 Возвращает DeformedPositionBuffer[GetIndex(T)]
```

<a id="sym-652964"></a>

## FHairStrandsDeformedResource::GetPositionOffset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 284 · function

```
FVector & FHairStrandsDeformedResource::GetPositionOffset(EFrameType T)
```

Границы Ctags · строки 284–284

```
284 Возвращает PositionOffset[GetIndex(T)]
```

<a id="sym-652965"></a>

## FHairStrandsDeformedResource::GetPositionOffsetBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 285 · function

```
const FRDGExternalBuffer & FHairStrandsDeformedResource::GetPositionOffsetBuffer(EFrameType T) const
```

Границы Ctags · строки 285–285

```
285 Возвращает DeformedOffsetBuffer[GetIndex(T)]
```

<a id="sym-652966"></a>

## FHairStrandsDeformedResource::GetPositionOffsetBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 286 · function

```
FRDGExternalBuffer & FHairStrandsDeformedResource::GetPositionOffsetBuffer(EFrameType T)
```

Границы Ctags · строки 286–286

```
286 Возвращает DeformedOffsetBuffer[GetIndex(T)]
```

<a id="sym-652967"></a>

## FHairStrandsDeformedResource::GetPositionOffset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 287 · function

```
const FVector & FHairStrandsDeformedResource::GetPositionOffset(EFrameType T) const
```

Границы Ctags · строки 287–287

```
287 Возвращает PositionOffset[GetIndex(T)]
```

<a id="sym-652968"></a>

## FHairStrandsDeformedResource::SetPositionOffset

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 288 · function

```
void FHairStrandsDeformedResource::SetPositionOffset(EFrameType T,const FVector & Offset)
```

AST · строки 288–288

```
288 Записывает в PositionOffset[GetIndex(T)] значение Offset
```

<a id="sym-652969"></a>

## FHairStrandsDeformedResource::SwapBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 289 · function

```
void FHairStrandsDeformedResource::SwapBuffer()
```

AST · строки 289–289

```
289 Записывает в CurrentIndex значение 1u - CurrentIndex
```

<a id="sym-652970"></a>

## FHairStrandsDeformedResource::GetUniqueViewID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 290 · function

```
uint32 & FHairStrandsDeformedResource::GetUniqueViewID(EFrameType T)
```

Границы Ctags · строки 290–290

```
290 Возвращает UniqueViewIDs[GetIndex(T)]
```

<a id="sym-652971"></a>

## FHairStrandsDeformedResource::GetUniqueViewID

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 291 · function

```
uint32 FHairStrandsDeformedResource::GetUniqueViewID(EFrameType T) const
```

AST · строки 291–291

```
291 Возвращает UniqueViewIDs[GetIndex(T)]
```

<a id="sym-652972"></a>

## FHairStrandsDeformedResource::GetDeformerBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 295 · prototype

```
FRDGExternalBuffer & FHairStrandsDeformedResource::GetDeformerBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651227)

Комментарий исходника

```
Return deformer buffers
```

<a id="sym-652973"></a>

## FHairStrandsDeformedResource::GetDeformerCurveAttributeBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 296 · prototype

```
FRDGExternalBuffer & FHairStrandsDeformedResource::GetDeformerCurveAttributeBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651228)

<a id="sym-652974"></a>

## FHairStrandsDeformedResource::GetDeformerPointAttributeBuffer

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 297 · prototype

```
FRDGExternalBuffer & FHairStrandsDeformedResource::GetDeformerPointAttributeBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651229)

<a id="sym-652975"></a>

## FHairStrandsInterpolationResource::FHairStrandsInterpolationResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 307 · prototype

```
FHairStrandsInterpolationResource::FHairStrandsInterpolationResource(FHairStrandsInterpolationBulkData & InBulkData,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651261)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-652976"></a>

## FHairStrandsInterpolationResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 310 · prototype

```
void FHairStrandsInterpolationResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651263)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652977"></a>

## FHairStrandsInterpolationResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 311 · prototype

```
void FHairStrandsInterpolationResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651264)

<a id="sym-652978"></a>

## FHairStrandsInterpolationResource::InternalGetOrRequestData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 312 · prototype

```
bool FHairStrandsInterpolationResource::InternalGetOrRequestData(uint32 InRequestedCurveCount,uint32 InRequestedPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651262)

<a id="sym-652979"></a>

## FHairStrandsInterpolationResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 313 · prototype

```
void FHairStrandsInterpolationResource::InternalResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651265)

<a id="sym-652980"></a>

## FHairStrandsInterpolationResource::InternalGetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 314 · function

```
FHairStrandsBulkCommon * FHairStrandsInterpolationResource::InternalGetBulkData()
```

Применяет унарный оператор & к BulkData и возвращает результат.

AST · строки 314–314

```
314 Возвращает &BulkData
```

<a id="sym-652981"></a>

## FHairStrandsInterpolationResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 317 · function

```
FString FHairStrandsInterpolationResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsInterpolationResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает TEXT("FHairStrandsInterpolationResource")
```

<a id="sym-652982"></a>

## FHairStrandsInterpolationResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 320 · function

```
uint32 FHairStrandsInterpolationResource::GetResourcesSize() const
```

AST · строки 320–326

```
322 Объявляет — uint32 Total = 0;
323 Обновляет Total операцией += с GetBufferTotalNumBytes(CurveInterpolationBuffer)
324 Обновляет Total операцией += с GetBufferTotalNumBytes(PointInterpolationBuffer)
325 Возвращает Total
```

<a id="sym-652983"></a>

## FHairStrandsInterpolationResource::UseSingleGuide

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 328 · function

```
bool FHairStrandsInterpolationResource::UseSingleGuide() const
```

AST · строки 328–328

```
328 Возвращает (BulkData.Header.Flags & FHairStrandsInterpolationBulkData::DataFlags_HasSingleGuideData) != 0
```

<a id="sym-652984"></a>

## FHairStrandsClusterResource::FHairStrandsClusterResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 340 · prototype

```
FHairStrandsClusterResource::FHairStrandsClusterResource(FHairStrandsClusterBulkData & Data,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651231)

<a id="sym-652985"></a>

## FHairStrandsClusterResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 343 · prototype

```
void FHairStrandsClusterResource::InternalAllocate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0652.md#sym-651233)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652986"></a>

## FHairStrandsClusterResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 344 · prototype

```
void FHairStrandsClusterResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651234)

<a id="sym-652987"></a>

## FHairStrandsClusterResource::InternalGetOrRequestData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 345 · prototype

```
bool FHairStrandsClusterResource::InternalGetOrRequestData(uint32 InRequestedCurveCount,uint32 InRequestedPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651232)

<a id="sym-652988"></a>

## FHairStrandsClusterResource::InternalResetLoadedSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 346 · prototype

```
void FHairStrandsClusterResource::InternalResetLoadedSize()
```

[Разбор связанной реализации](symbols-0652.md#sym-651235)

<a id="sym-652989"></a>

## FHairStrandsClusterResource::InternalGetBulkData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 347 · function

```
FHairStrandsBulkCommon * FHairStrandsClusterResource::InternalGetBulkData()
```

Применяет унарный оператор & к BulkData и возвращает результат.

AST · строки 347–347

```
347 Возвращает &BulkData
```

<a id="sym-652990"></a>

## FHairStrandsClusterResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 350 · function

```
FString FHairStrandsClusterResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsClusterResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает TEXT("FHairStrandsClusterResource")
```

<a id="sym-652991"></a>

## FHairStrandsClusterResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 353 · function

```
uint32 FHairStrandsClusterResource::GetResourcesSize() const
```

AST · строки 353–360

```
355 Объявляет — uint32 Total = 0;
356 Обновляет Total операцией += с GetBufferTotalNumBytes(ClusterInfoBuffer)
357 Обновляет Total операцией += с GetBufferTotalNumBytes(CurveToClusterIdBuffer)
358 Обновляет Total операцией += с GetBufferTotalNumBytes(PointLODBuffer)
359 Возвращает Total
```

<a id="sym-652992"></a>

## FHairStrandsCullingResource::FHairStrandsCullingResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 376 · prototype

```
FHairStrandsCullingResource::FHairStrandsCullingResource(uint32 InPointCount,uint32 InCurveCount,uint32 InClusterCount,const FHairResourceName & InResourceName,const FName & InOwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651236)

<a id="sym-652993"></a>

## FHairStrandsCullingResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 379 · prototype

```
void FHairStrandsCullingResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651237)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652994"></a>

## FHairStrandsCullingResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 380 · prototype

```
void FHairStrandsCullingResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651238)

<a id="sym-652995"></a>

## FHairStrandsCullingResource::GetFriendlyName

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 383 · function

```
FString FHairStrandsCullingResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FHairStrandsCullingResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает TEXT("FHairStrandsCullingResource")
```

<a id="sym-652996"></a>

## FHairStrandsCullingResource::GetResourcesSize

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 386 · function

```
uint32 FHairStrandsCullingResource::GetResourcesSize() const
```

AST · строки 386–394

```
388 Объявляет — uint32 Total = 0;
389 Обновляет Total операцией += с GetBufferTotalNumBytes(Resources.DrawIndirectBuffer)
390 Обновляет Total операцией += с GetBufferTotalNumBytes(Resources.DrawIndirectRasterComputeBuffer)
391 Обновляет Total операцией += с GetBufferTotalNumBytes(Resources.CulledCurveBuffer)
392 Обновляет Total операцией += с GetBufferTotalNumBytes(Resources.CulledVertexIdBuffer)
393 Возвращает Total
```

<a id="sym-652997"></a>

## FHairStrandsLODRestRootResource::FHairStrandsLODRestRootResource

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 406 · prototype

```
FHairStrandsLODRestRootResource::FHairStrandsLODRestRootResource(TArray<FHairStrandsRootBulkData> & InBulkDataArray,int32 InBulkDataIndex,EHairStrandsResourcesType CurveType,uint32 InMeshLODIndex,const FHairResourceName & ResourceName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0652.md#sym-651239)

Комментарий исходника

```
Build the hair strands resource
```

<a id="sym-652998"></a>

## FHairStrandsLODRestRootResource::InternalAllocate

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 409 · prototype

```
void FHairStrandsLODRestRootResource::InternalAllocate(FRDGBuilder & GraphBuilder,uint32 InCurveCount,uint32 InPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651242)

Комментарий исходника

```
Init/Release buffers
```

<a id="sym-652999"></a>

## FHairStrandsLODRestRootResource::InternalRelease

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 410 · prototype

```
void FHairStrandsLODRestRootResource::InternalRelease()
```

[Разбор связанной реализации](symbols-0652.md#sym-651243)

<a id="sym-653000"></a>

## FHairStrandsLODRestRootResource::InternalGetOrRequestData

Plugins/Runtime/HairStrands/Source/HairStrandsCore/Public/GroomResources.h, строка 411 · prototype

```
bool FHairStrandsLODRestRootResource::InternalGetOrRequestData(uint32 InRequestedCurveCount,uint32 InRequestedPointCount)
```

[Разбор связанной реализации](symbols-0652.md#sym-651241)

