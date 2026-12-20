# ClonerEffector

[Все модули](README.md)

## `` CEClonerComponent:ConvertToDynamicMesh ``

Преобразует симуляцию клонировщика в одиночную динамическую сетку; это ресурсоёмкая операция

`` /Script/ClonerEffector.CEClonerComponent:ConvertToDynamicMesh ``

## `` CEClonerComponent:ConvertToDynamicMeshes ``

Преобразует симуляцию клонировщика в динамические сетки; это ресурсоёмкая операция

`` /Script/ClonerEffector.CEClonerComponent:ConvertToDynamicMeshes ``

## `` CEClonerComponent:ConvertToInstancedStaticMeshes ``

Преобразует симуляцию клонировщика в экземпляры динамических сеток; это ресурсоёмкая операция

`` /Script/ClonerEffector.CEClonerComponent:ConvertToInstancedStaticMeshes ``

## `` CEClonerComponent:ConvertToStaticMesh ``

Преобразует симуляцию клонировщика в одиночную статичную сетку; это ресурсоёмкая операция

`` /Script/ClonerEffector.CEClonerComponent:ConvertToStaticMesh ``

## `` CEClonerComponent:ConvertToStaticMeshes ``

Преобразует симуляцию клонировщика в статичные сетки; это ресурсоёмкая операция

`` /Script/ClonerEffector.CEClonerComponent:ConvertToStaticMeshes ``

## `` CEClonerComponent:CreateDefaultActorAttached ``

Это позволяет создать новый актор по умолчанию, прикрепляемый к этому клонировщику, если к нему ничего не прикреплено

`` /Script/ClonerEffector.CEClonerComponent:CreateDefaultActorAttached ``

## `` CEClonerComponent:ForceUpdateCloner ``

Это приведёт к обновлению дерева присоединения клонировщика

`` /Script/ClonerEffector.CEClonerComponent:ForceUpdateCloner ``

## `` CEClonerComponent:GetActiveExtensions ``

Получает все активные расширения этого клонировщика
@param OutExtensions [Out] Активные расширения

`` /Script/ClonerEffector.CEClonerComponent:GetActiveExtensions ``

## `` CEClonerComponent:GetAttachmentCount ``

Возвращает количество корневых вложений, находящихся в данный момент на этом клонировщике

`` /Script/ClonerEffector.CEClonerComponent:GetAttachmentCount ``

## `` CEClonerComponent:GetClonerLayoutNames ``

Получает все доступные названия макетов

`` /Script/ClonerEffector.CEClonerComponent:GetClonerLayoutNames ``

## `` CEClonerComponent:GetClonerTreeBehaviorNames ``

Получает все доступные названия реализаций древовидной логики

`` /Script/ClonerEffector.CEClonerComponent:GetClonerTreeBehaviorNames ``

## `` CEClonerComponent:GetMeshCount ``

Возвращает количество сеток, которые обрабатывает в данный момент этот клонировщик

`` /Script/ClonerEffector.CEClonerComponent:GetMeshCount ``

## `` CEClonerComponent:OpenClonerSettings ``

Открыть настройки проекта для клонировщика

`` /Script/ClonerEffector.CEClonerComponent:OpenClonerSettings ``

## `` CEClonerEffectorExtension:CreateLinkedEffector ``

Это позволяет создать новый актор эффектора; установите с ним связь и выберите его

`` /Script/ClonerEffector.CEClonerEffectorExtension:CreateLinkedEffector ``

## `` CEClonerEffectorExtension:GetEffectorCount ``

Получает количество эффекторов, применённых к этому клонировщику

`` /Script/ClonerEffector.CEClonerEffectorExtension:GetEffectorCount ``

## `` CEClonerEffectorExtension:IsEffectorLinked ``

Проверяет наличие связи источника эффекта с этим клонировщиком

`` /Script/ClonerEffector.CEClonerEffectorExtension:IsEffectorLinked ``

## `` CEClonerEffectorExtension:LinkEffector ``

Привязывает эффекторы нового актора для применения трансформации к клонам

`` /Script/ClonerEffector.CEClonerEffectorExtension:LinkEffector ``

## `` CEClonerEffectorExtension:UnlinkEffector ``

Отсоединяет актор эффектора и сбрасывает симуляцию клонировщика

`` /Script/ClonerEffector.CEClonerEffectorExtension:UnlinkEffector ``

## `` CEClonerLayoutBase:IsLayoutActive ``

Означает использование этой системы компоновки в клонировщике

`` /Script/ClonerEffector.CEClonerLayoutBase:IsLayoutActive ``

## `` CEClonerLibrary:GetClonerExtensionClasses ``

Получает все классы расширения, доступные клонировщику
@param OutExtensionClasses [Out] Доступные классы расширения

`` /Script/ClonerEffector.CEClonerLibrary:GetClonerExtensionClasses ``

## `` CEClonerLibrary:GetClonerLayoutClass ``

Получает класс компоновки по названию компоновки
@param InLayoutName Название компоновки, для которой получается класс
@param OutLayoutClass [Out] Класс компоновки
@return Возвращает true, если класс компоновки получен

`` /Script/ClonerEffector.CEClonerLibrary:GetClonerLayoutClass ``

## `` CEClonerLibrary:GetClonerLayoutClasses ``

Получает все классы компоновки, доступные клонировщику
@param OutLayoutClasses [Out] Доступные классы компоновки

`` /Script/ClonerEffector.CEClonerLibrary:GetClonerLayoutClasses ``

## `` CEClonerLibrary:GetClonerLayoutName ``

Получает название компоновки по классу компоновки
@param InLayoutClass Класс компоновки, для которой получается класс
@param OutLayoutName [Out] Название компоновки
@return Возвращает true, если название компоновки получено

`` /Script/ClonerEffector.CEClonerLibrary:GetClonerLayoutName ``

## `` CEClonerLibrary:GetClonerLayoutNames ``

Получает все названия компоновок
@param OutLayoutNames [Out] Названия компоновок
@return Возвращает true, если названия компоновок получены

`` /Script/ClonerEffector.CEClonerLibrary:GetClonerLayoutNames ``

## `` CEClonerLibrary:SetClonerLayoutByClass ``

Устанавливает активную компоновку клонировщика и ждёт, пока она загрузится и станет активной
@param InWorldContext Объект контекста мира
@param InLatentInfo Информация скрытого действия
@param InCloner Целевой компонент клонировщика
@param InLayoutClass Класс компоновки клонировщика
@param bOutSuccess [Out] true, если задан класс компоновки
@param OutLayout [Out] Объект компоновки, соответствующий классу компоновки

`` /Script/ClonerEffector.CEClonerLibrary:SetClonerLayoutByClass ``

## `` CEClonerLibrary:SetClonerLayoutByName ``

Устанавливает активную компоновку клонировщика и ждёт, пока она загрузится и станет активной
@param InWorldContext Объект контекста мира
@param InLatentInfo Информация скрытого действия
@param InCloner Целевой компонент клонировщика
@param InLayoutName Название компоновки клонировщика
@param bOutSuccess [Out] true, если задан класс компоновки
@param OutLayout [Out] Объект компоновки, соответствующий классу компоновки

`` /Script/ClonerEffector.CEClonerLibrary:SetClonerLayoutByName ``

## `` CEClonerSplineLayout:SpawnLinkedSplineActor ``

Создаёт актора с компонентом сплайна и связывает его со структурой клонировщика

`` /Script/ClonerEffector.CEClonerSplineLayout:SpawnLinkedSplineActor ``

## `` CEEffectorComponent:GetChannelIdentifier ``

Получить идентификатор канала источника эффекта

`` /Script/ClonerEffector.CEEffectorComponent:GetChannelIdentifier ``

## `` CEEffectorComponent:GetEffectorModeNames ``

Получает все доступные названия режимов

`` /Script/ClonerEffector.CEEffectorComponent:GetEffectorModeNames ``

## `` CEEffectorComponent:GetEffectorTypeNames ``

Получает все доступные названия типов

`` /Script/ClonerEffector.CEEffectorComponent:GetEffectorTypeNames ``

## `` CEEffectorLibrary:GetEffectorEffectClasses ``

Получает все классы эффектов, доступные для эффектора
@param OutEffectClasses [Out] Доступные классы эффектов

`` /Script/ClonerEffector.CEEffectorLibrary:GetEffectorEffectClasses ``

## `` CEEffectorLibrary:GetEffectorModeClasses ``

Получает все классы режима, доступные источнику эффекта
@param OutModeClasses [Out] Доступные классы режима

`` /Script/ClonerEffector.CEEffectorLibrary:GetEffectorModeClasses ``

## `` CEEffectorLibrary:GetEffectorTypeClasses ``

Получает все классы типа, доступные источнику эффекта
@param OutTypeClasses [Out] Доступные классы типа

`` /Script/ClonerEffector.CEEffectorLibrary:GetEffectorTypeClasses ``

## `` CEEffectorLibrary:GetEffectorTypeNames ``

Получает все классы типа, доступные источнику эффекта
@param OutTypeNames [Out] Доступные названия типа

`` /Script/ClonerEffector.CEEffectorLibrary:GetEffectorTypeNames ``

