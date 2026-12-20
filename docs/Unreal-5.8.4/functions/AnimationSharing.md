# AnimationSharing

[Все модули](README.md)

## `` AnimSharingStateInstance:GetInstancedActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationSharing.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AnimationSharing.AnimSharingStateInstance:GetInstancedActors ``

## `` AnimationSharingManager:AnimationSharingEnabled ``

Возвращает значение, указывающее, включено ли распространение анимации

Результат — `` bool ``.

Категория — AnimationSharing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/AnimationSharing.AnimationSharingManager:AnimationSharingEnabled ``

## `` AnimationSharingManager:CreateAnimationSharingManager ``

Создание диспетчера распространения анимации с помощью предоставленных настроек

Результат — `` bool ``.

Категория — AnimationSharing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Setup `` | `` UAnimationSharingSetup* `` | const | — |

`` /Script/AnimationSharing.AnimationSharingManager:CreateAnimationSharingManager ``

## `` AnimationSharingManager:GetAnimationSharingManager ``

Возвращает AnimationSharing Manager; nullptr — при отсутствии соответствующей настройки

Результат — `` UAnimationSharingManager* ``.

Категория — AnimationSharing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/AnimationSharing.AnimationSharingManager:GetAnimationSharingManager ``

## `` AnimationSharingManager:RegisterActorWithSkeletonBP ``

Зарегистрировать актор в данном диспетчере распространения анимации в соответствии с SharingSkeleton

Результат — `` bool ``.

Категория — AnimationSharing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` SharingSkeleton `` | `` USkeleton* `` | const | — |

`` /Script/AnimationSharing.AnimationSharingManager:RegisterActorWithSkeletonBP ``

## `` AnimationSharingStateProcessor:GetAnimationStateEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEnum* ``.

Категория — AnimationSharing.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/AnimationSharing.AnimationSharingStateProcessor:GetAnimationStateEnum ``

## `` AnimationSharingStateProcessor:ProcessActorState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationSharing.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutState `` | `` int32 `` | out | — |
| `` InActor `` | `` AActor* `` | — | — |
| `` CurrentState `` | `` uint8 `` | — | — |
| `` OnDemandState `` | `` uint8 `` | — | — |
| `` bShouldProcess `` | `` bool `` | out | — |

`` /Script/AnimationSharing.AnimationSharingStateProcessor:ProcessActorState ``

