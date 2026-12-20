# ACLPlugin

[Все модули](README.md)

## `` AnimationCompressionLibraryDatabase:GetVisualFidelity ``

В метаданных движка назначение этой функции не описано.

Результат — `` ACLVisualFidelity ``.

Категория — Animation|ACL.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DatabaseAsset `` | `` UAnimationCompressionLibraryDatabase* `` | — | — |

`` /Script/ACLPlugin.AnimationCompressionLibraryDatabase:GetVisualFidelity ``

## `` AnimationCompressionLibraryDatabase:SetVisualFidelity ``

Запустить скрытое изменение качества базы данных посредством подгрузки на входе/выходе по мере необходимости.

Результат — `` void ``.

Категория — Animation|ACL.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` DatabaseAsset `` | `` UAnimationCompressionLibraryDatabase* `` | — | — |
| `` Result `` | `` ACLVisualFidelityChangeResult `` | out | — |
| `` VisualFidelity `` | `` ACLVisualFidelity `` | — | `` Highest `` |

`` /Script/ACLPlugin.AnimationCompressionLibraryDatabase:SetVisualFidelity ``

