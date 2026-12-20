# AnimationBudgetAllocator

[Все модули](README.md)

## `` AnimationBudgetBlueprintLibrary:EnableAnimationBudget ``

Включить/отключить систему расчёта выделенного объёма памяти для анимации.
Обратите внимание, что систему также можно отключить глобально с помощью CVar, что отменяет эту настройку.

`` /Script/AnimationBudgetAllocator.AnimationBudgetBlueprintLibrary:EnableAnimationBudget ``

## `` AnimationBudgetBlueprintLibrary:SetAnimationBudgetParameters ``

Установить параметры системы выделения объёма памяти для анимации.
Примечание: эти параметры также можно установить глобально, используя CVar.

`` /Script/AnimationBudgetAllocator.AnimationBudgetBlueprintLibrary:SetAnimationBudgetParameters ``

## `` SkeletalMeshComponentBudgeted:SetAutoRegisterWithBudgetAllocator ``

Установить для этого компонента автоматическую регистрацию в распределителе выделенного объёма памяти

`` /Script/AnimationBudgetAllocator.SkeletalMeshComponentBudgeted:SetAutoRegisterWithBudgetAllocator ``

