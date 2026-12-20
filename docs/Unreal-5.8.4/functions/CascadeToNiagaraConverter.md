# CascadeToNiagaraConverter

[Все модули](README.md)

## `` FXConverterUtilitiesLibrary:CreateScriptContext ``

Сценарий Niagara и вспомогательные функции ввода сценария

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:CreateScriptContext ``

## `` FXConverterUtilitiesLibrary:CreateSkeletalMeshDataInterface ``

Вспомогательные функции DI Niagara

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:CreateSkeletalMeshDataInterface ``

## `` FXConverterUtilitiesLibrary:CreateSystemConversionContext ``

Вспомогательные функции генераторов и система Niagara

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:CreateSystemConversionContext ``

## `` FXConverterUtilitiesLibrary:GetCascadeSystemEmitters ``

Генератор Cascade и блок получения значения ParticleLodLevel

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:GetCascadeSystemEmitters ``

## `` FXConverterUtilitiesLibrary:GetDistributionMinMaxValues ``

Блоки получения значений распределения Cascade

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:GetDistributionMinMaxValues ``

## `` FXConverterUtilitiesLibrary:GetLongPackagePath ``

Общие утилиты

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:GetLongPackagePath ``

## `` FXConverterUtilitiesLibrary:KeysFromInterpCurveFloat ``

Помощники кривой Cascade

`` /Script/CascadeToNiagaraConverter.FXConverterUtilitiesLibrary:KeysFromInterpCurveFloat ``

## `` NiagaraEmitterConversionContext:AddRenderer ``

Добавляет модуль отрисовки к этому контексту преобразования генератора через свойства модуля отрисовки.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:AddRenderer ``

## `` NiagaraEmitterConversionContext:Finalize ``

Применить все ожидающие UNiagaraScriptConversionContexts и UNiagaraRendererProperties к этому
UNiagaraEmitterContext, создав входные данные буфера обмена и вставив их в
контекст преобразования генератора.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:Finalize ``

## `` NiagaraEmitterConversionContext:FindOrAddModuleEventScript ``

Найти контекст преобразования сценария модуля или добавить его в контекст преобразования генератора для категории событий. Если контекст преобразования сценария
не найден по строке названия, то создаётся новый и инициализируется из NiagaraScriptAssetData.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:FindOrAddModuleEventScript ``

## `` NiagaraEmitterConversionContext:FindOrAddModuleScript ``

Найти или добавить контекст преобразования сценария в этот контекст преобразования генератора. Если контекст преобразования сценария
не найден по строке названия, то создаётся новый и инициализируется из NiagaraScriptAssetData.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:FindOrAddModuleScript ``

## `` NiagaraEmitterConversionContext:FindRenderer ``

Найти добавленные свойства модуля отрисовки по строке названия.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:FindRenderer ``

## `` NiagaraEmitterConversionContext:Log ``

Записать сообщение для генератора в журнал сообщений Niagara.
@param Message               Отображаемая строка сообщения.
@param Severity              Серьёзность сообщения.
@param bIsVerbose    Сообщение будет подробным и будет отображаться с учётом условий.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:Log ``

## `` NiagaraEmitterConversionContext:SetParameterDirectly ``

Добавить модуль установки параметра генератору частиц, который управляется этим контекстом преобразования генератора частиц.

`` /Script/CascadeToNiagaraConverter.NiagaraEmitterConversionContext:SetParameterDirectly ``

## `` NiagaraScriptConversionContext:Log ``

Записать сообщение в стек и в журнал сообщений Niagara для модуля, связанного с этим сценарием.
@param Message               Отображаемая строка сообщения.
@param Severity              Серьёзность сообщения.
@param bIsVerbose    Сообщение будет подробным и будет отображаться с учётом условий.

`` /Script/CascadeToNiagaraConverter.NiagaraScriptConversionContext:Log ``

## `` NiagaraScriptConversionContext:SetParameter ``

Установить параметр сценария, который содержит этот контекст преобразования сценария.
@param ParameterName         Название целевого параметра.
@param ParameterInput        Задаваемое значение параметра.
@return Статус установления параметра.

`` /Script/CascadeToNiagaraConverter.NiagaraScriptConversionContext:SetParameter ``

## `` NiagaraSystemConversionContext:AddEmptyEmitter ``

Добавляет пустой генератор в систему и возвращает контекст преобразования генератора.

`` /Script/CascadeToNiagaraConverter.NiagaraSystemConversionContext:AddEmptyEmitter ``

## `` NiagaraSystemConversionContext:AddTemplateEmitter ``

Добавить в систему генератор на основе указанного шаблона и вернуть контекст преобразования генератора.

`` /Script/CascadeToNiagaraConverter.NiagaraSystemConversionContext:AddTemplateEmitter ``

## `` NiagaraSystemConversionContext:Finalize ``

Применить все ожидающие UNiagaraScriptConversionContexts и UNiagaraRendererProperties к принадлежащим
UNiagaraEmitterContexts, создав входные данные буфера обмена и вставив их в
контекст преобразования генератора.
Затем скомпилировать систему, чтобы изменения вступили в силу.

`` /Script/CascadeToNiagaraConverter.NiagaraSystemConversionContext:Finalize ``

