# Foliage

[Все модули](README.md)

## `` FoliageStatistics:FoliageOverlappingBoxCount ``

Получает количество экземпляров, накладывающихся на заданный кубоид
@param StaticMesh Учитываемая сетка
@param Box Кубоид, на который происходит наложение

Результат — `` int32 ``.

Категория — Foliage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` Box `` | `` FBox `` | — | — |

`` /Script/Foliage.FoliageStatistics:FoliageOverlappingBoxCount ``

## `` FoliageStatistics:FoliageOverlappingBoxTransforms ``

Получить преобразование каждого экземпляра, перекрывающего предоставленный элемент FBox
    @param StaticMesh Сетка, экземпляры которой создаются
    @param Box Поле, используемое для наложения.
    @param OutTransforms Массив, заполняемый преобразованиями

Результат — `` void ``.

Категория — Foliage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` Box `` | `` FBox `` | — | — |
| `` OutTransforms `` | `` TArray<FTransform> `` | out | — |

`` /Script/Foliage.FoliageStatistics:FoliageOverlappingBoxTransforms ``

## `` FoliageStatistics:FoliageOverlappingSphereCount ``

Подсчитывает, сколько экземпляров растительности перекрывает данную сферу

@param        Mesh                    Статичная сетка, интересующая нас при подсчёте
@param        CenterPosition  Центральная позиция сферы
@param        Radius                  Радиус сферы.

возвращает количество экземпляров растительности со значением сетки Mesh, перекрывающих сферу

Результат — `` int32 ``.

Категория — Foliage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` CenterPosition `` | `` FVector `` | — | — |
| `` Radius `` | `` float `` | — | — |

`` /Script/Foliage.FoliageStatistics:FoliageOverlappingSphereCount ``

## `` InstancePointDamageSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceIndex `` | `` int32 `` | — | — |
| `` Damage `` | `` float `` | — | — |
| `` InstigatedBy `` | `` AController* `` | — | — |
| `` HitLocation `` | `` FVector `` | — | — |
| `` ShotFromDirection `` | `` FVector `` | — | — |
| `` DamageType `` | `` UDamageType* `` | const | — |
| `` DamageCauser `` | `` AActor* `` | — | — |

`` /Script/Foliage.InstancePointDamageSignature__DelegateSignature ``

## `` InstanceRadialDamageSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instances `` | `` TArray<int32> `` | out, reference, const | — |
| `` Damages `` | `` TArray<float> `` | out, reference, const | — |
| `` InstigatedBy `` | `` AController* `` | — | — |
| `` Origin `` | `` FVector `` | — | — |
| `` MaxRadius `` | `` float `` | — | — |
| `` DamageType `` | `` UDamageType* `` | const | — |
| `` DamageCauser `` | `` AActor* `` | — | — |

`` /Script/Foliage.InstanceRadialDamageSignature__DelegateSignature ``

## `` InstancedFoliageActor:AddInstances ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Foliage.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` InFoliageType `` | `` UFoliageType* `` | — | — |
| `` InTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/Foliage.InstancedFoliageActor:AddInstances ``

## `` InstancedFoliageActor:RemoveAllInstances ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Foliage.

Флаги — Final, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` InFoliageType `` | `` UFoliageType* `` | — | — |

`` /Script/Foliage.InstancedFoliageActor:RemoveAllInstances ``

## `` InteractiveFoliageActor:CapsuleTouched ``

Вызывается при касании капсулы

Результат — `` void ``.

Флаги — Final, Native, Protected, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OverlappedComp `` | `` UPrimitiveComponent* `` | — | — |
| `` Other `` | `` AActor* `` | — | — |
| `` OtherComp `` | `` UPrimitiveComponent* `` | — | — |
| `` OtherBodyIndex `` | `` int32 `` | — | — |
| `` bFromSweep `` | `` bool `` | — | — |
| `` OverlapInfo `` | `` FHitResult `` | out, reference, const | — |

`` /Script/Foliage.InteractiveFoliageActor:CapsuleTouched ``

## `` ProceduralFoliageSpawner:Simulate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ProceduralFoliageSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumSteps `` | `` int32 `` | — | `` -1 `` |

`` /Script/Foliage.ProceduralFoliageSpawner:Simulate ``

