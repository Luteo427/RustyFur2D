# AnimationModifiers

[Все модули](README.md)

## `` AnimationModifier:OnApply ``

Выполняется при инициализации анимации (платформенно-ориентированное событие для отладки или тестирования)

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/AnimationModifiers.AnimationModifier:OnApply ``

## `` AnimationModifier:OnRevert ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/AnimationModifiers.AnimationModifier:OnRevert ``

## `` AnimationModifiersAssetUserData:AddAnimationModifierOfClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` InModifierClass `` | `` TSubclassOf<UAnimationModifier> `` | — | — |

`` /Script/AnimationModifiers.AnimationModifiersAssetUserData:AddAnimationModifierOfClass ``

