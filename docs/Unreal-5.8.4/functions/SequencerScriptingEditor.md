# SequencerScriptingEditor

[Все модули](README.md)

## `` CheckCanCompleteDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate.

`` /Script/SequencerScriptingEditor.CheckCanCompleteDelegate__DelegateSignature ``

## `` OnRenderMovieStopped__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/SequencerScriptingEditor.OnRenderMovieStopped__DelegateSignature ``

## `` SequencerCurveEditorObject:ApplyFilter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filter `` | `` UCurveEditorFilterBase* `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:ApplyFilter ``

## `` SequencerCurveEditorObject:CloseCurveEditor ``

Закрыть редактор кривых

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:CloseCurveEditor ``

## `` SequencerCurveEditorObject:DeleteColorForChannels ``

Удалить для указанного канала, идентифицируемого его классом и идентификатором.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | out | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:DeleteColorForChannels ``

## `` SequencerCurveEditorObject:EmptySelection ``

Очищает текущий выбор.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:EmptySelection ``

## `` SequencerCurveEditorObject:GetChannelsWithSelectedKeys ``

Получает канал с выбранными опорными кадрами

Результат — `` TArray<FSequencerChannelProxy> ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:GetChannelsWithSelectedKeys ``

## `` SequencerCurveEditorObject:GetCustomColorForChannel ``

Получить настраиваемый цвет для указанного канала, идентифицируемого его классом и идентификатором, при отсутствии такового возвращает белый цвет

Результат — `` FLinearColor ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:GetCustomColorForChannel ``

## `` SequencerCurveEditorObject:GetSelectedKeys ``

Получает выбранные ключи для этого канала

Результат — `` TArray<int32> ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelProxy `` | `` FSequencerChannelProxy `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:GetSelectedKeys ``

## `` SequencerCurveEditorObject:HasCustomColorForChannel ``

Определить, существует ли пользовательский цвет для указанного канала, идентифицируемого его классом и идентификатором

Результат — `` bool ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:HasCustomColorForChannel ``

## `` SequencerCurveEditorObject:IsCurveEditorOpen ``

Означает, что редактор кривых открыт

Результат — `` bool ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:IsCurveEditorOpen ``

## `` SequencerCurveEditorObject:IsCurveShown ``

Отображать кривую

Результат — `` bool ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Channel `` | `` FSequencerChannelProxy `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:IsCurveShown ``

## `` SequencerCurveEditorObject:OpenCurveEditor ``

Открыть редактор кривых

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:OpenCurveEditor ``

## `` SequencerCurveEditorObject:SelectKeys ``

Выбрать опорные кадры

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Channel `` | `` FSequencerChannelProxy `` | out, reference, const | — |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:SelectKeys ``

## `` SequencerCurveEditorObject:SetCustomColorForChannel ``

Установить пользовательский цвет для указанного канала, идентифицируемого его классом и идентификатором. Сохраняется в пользовательских настройках редактора.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |
| `` NewColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:SetCustomColorForChannel ``

## `` SequencerCurveEditorObject:SetCustomColorForChannels ``

Установить пользовательский цвет для указанных каналов, идентифицируемых его классом и идентификаторами. Сохраняется в пользовательских настройках редактора.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifiers `` | `` TArray<FString> `` | out, reference, const | — |
| `` NewColors `` | `` TArray<FLinearColor> `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:SetCustomColorForChannels ``

## `` SequencerCurveEditorObject:SetRandomColorForChannels ``

Установить случайные цвета для указанных каналов, идентифицируемых его классом и идентификаторами. Сохраняется в пользовательских настройках редактора.

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifiers `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:SetRandomColorForChannels ``

## `` SequencerCurveEditorObject:ShowCurve ``

Показать кривую

Результат — `` void ``.

Категория — Sequencer Curve Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Channel `` | `` FSequencerChannelProxy `` | out, reference, const | — |
| `` bShowCurve `` | `` bool `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerCurveEditorObject:ShowCurve ``

## `` SequencerToolsFunctionLibrary:CancelMovieRender ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Movie Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:CancelMovieRender ``

## `` SequencerToolsFunctionLibrary:ClearLinkedAnimSequences ``

Удалить все связанные последовательности анимации между этим видеорядом и любыми связанными последовательностями анимации

@InLevelSequence LevelSequence, связи которого нужно удалить

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ClearLinkedAnimSequences ``

## `` SequencerToolsFunctionLibrary:CreateEvent ``

Создать событие на основе предварительно созданной конечной точки схемы и полезных данных. Полученное событие добавляется только
в канал секции, заданного в качестве параметра.
@param InSequence Основной видеоряд, который содержит дорожку событий и к которому нужно добавить полученное событие.
@param InSection Секция дорожки событий основного видеоряда.
@param InEndpoint Предварительно созданная конечная точка.
@param InPayload Значения, переданные в событие как полезные данные, количество которых должно соответствовать количеству названий переменных полезных данных в @InEndpoint.
@return Возвращает созданное событие видеоролика.
@see См. CreateQuickBinding

Результат — `` FMovieSceneEvent ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InSection `` | `` UMovieSceneEventSectionBase* `` | — | — |
| `` InEndpoint `` | `` FSequencerQuickBindingResult `` | out, reference, const | — |
| `` InPayload `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:CreateEvent ``

## `` SequencerToolsFunctionLibrary:CreateQuickBinding ``

Создать быструю привязку к методу составляющей актора для использования в последовательности событий.
@param InActor Актор для привязки
@param InFunctionName Название метода, отображаемое в редакторе Blueprint. Например, "Установить масштаб трёхмерного актора"
@param bCallInEditor Возможность вызова события в редакторе.
@return Возвращает созданную привязку.

Результат — `` FSequencerQuickBindingResult ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InObject `` | `` UObject* `` | — | — |
| `` InFunctionName `` | `` FString `` | — | — |
| `` bCallInEditor `` | `` bool `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:CreateQuickBinding ``

## `` SequencerToolsFunctionLibrary:ExportAnimSequence ``

Экспорт, переданный в привязке как последовательность анимации. Примечание: используйте, когда требуется выполнить экспорт без открытого видеоряда в Sequencer, и
учитывайте, что допустимыми будут все временные акторы, которые могут быть динамически созданы и уничтожены. Если временный актор не будет полностью создан и у вас есть
открытый Sequencer, используйте вместо этого функцию UControlRigSequencerEditorLibrary::ExportAnimSequenceFromSequencer.

@InWorld Экспортируемый мир
@InSequence Экспортируемая последовательность
@AnimSequence Последовательность AnimSequence, в которую происходит сохранение.
@ExportOption Параметры экспорта для последовательности.
@InBinding Привязка к экспорту, в которой есть компонент skelmesh
@InAnimSequenceFilename Создаваемый файл
@bCreateLink  Если true, будет создана связь между последовательностью анимации и видеорядом

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` Sequence `` | `` ULevelSequence* `` | — | — |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExportOptions `` | `` UAnimSeqExportOption* `` | — | — |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bCreateLink `` | `` bool `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ExportAnimSequence ``

## `` SequencerToolsFunctionLibrary:ExportAnimSequenceWaitForDelegate ``

Версия ExportAnimSequence, которая будет появляться во всех акторах в последовательности, а затем будет ожидать, пока предоставленный делегат вернёт значение true перед экспортом.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` Sequence `` | `` ULevelSequence* `` | — | — |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExportOptions `` | `` UAnimSeqExportOption* `` | — | — |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bCreateLink `` | `` bool `` | — | — |
| `` Delegate `` | `` FCheckCanCompleteDelegate `` | const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ExportAnimSequenceWaitForDelegate ``

## `` SequencerToolsFunctionLibrary:ExportFBXFromControlRig ``

Экспортирует FBX из эпизода в опорный кадр дорожки регулятора каркаса актора с указанным названием.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` ULevelSequence* `` | — | — |
| `` ActorWithControlRigTrack `` | `` FString `` | — | — |
| `` ExportFBXControlRigSettings `` | `` UMovieSceneUserExportFBXControlRigSettings* `` | const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ExportFBXFromControlRig ``

## `` SequencerToolsFunctionLibrary:ExportLevelSequenceFBX ``

Экспорт переданных привязок и дорожек в FBX

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParams `` | `` FSequencerExportFBXParams `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ExportLevelSequenceFBX ``

## `` SequencerToolsFunctionLibrary:GetAnimSequenceLinkFromLevelSequence ``

Получить ссылки на последовательности анимации, если они существуют в этом видеоряде

@InLevelSequence LevelSequence, от которой получается ссылка
@return Возвращает связанный объект (если существует) или nullptr (если не существует)

Результат — `` ULevelSequenceAnimSequenceLink* ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:GetAnimSequenceLinkFromLevelSequence ``

## `` SequencerToolsFunctionLibrary:GetBoundObjects ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FSequencerBoundObjects> ``.

Категория — Editor Scripting | Sequencer Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |
| `` InRange `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:GetBoundObjects ``

## `` SequencerToolsFunctionLibrary:GetLevelSequenceLinkFromAnimSequence ``

Получить ссылку на видеоряд, если он существует в этой последовательности анимации

@InAnimSequence AnimSequence от которой получается ссылка
@return Возвращает связанный объект (если существует) или nullptr (если не существует)

Результат — `` UAnimSequenceLevelSequenceLink* ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAnimSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:GetLevelSequenceLinkFromAnimSequence ``

## `` SequencerToolsFunctionLibrary:GetObjectBindings ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FSequencerBoundObjects> ``.

Категория — Editor Scripting | Sequencer Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InObject `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` InRange `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:GetObjectBindings ``

## `` SequencerToolsFunctionLibrary:ImportFBXToControlRig ``

Импорт FBX в регулятор каркаса с указанным названием дорожки

@param InWorld Мир, в который выполняется импорт
@InSequence InSequence для импорта
@ActorWithControlRigTrack ActorWithControlRigTrack Название актора с дорожкой регулятора каркаса, в которую осуществляется импорт
@SelectedControlRigNames Список выбранных названий регуляторов каркаса. Будет их использовать, если ImportFBXControlRigSettings->bImportOntoSelectedControls — true
@ImportFBXControlRigSettings Настройки для управления импортом.
@InImportFileName Путь к файлу fbx для создания

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` ActorWithControlRigTrack `` | `` FString `` | — | — |
| `` SelectedControlRigNames `` | `` TArray<FString> `` | out, reference, const | — |
| `` ImportFBXControlRigSettings `` | `` UMovieSceneUserImportFBXControlRigSettings* `` | — | — |
| `` ImportFilename `` | `` FString `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ImportFBXToControlRig ``

## `` SequencerToolsFunctionLibrary:ImportLevelSequenceFBX ``

Импорт FBX на переданные привязки

@InWorld Мир, в который выполняется импорт
@InSequence InSequence для импорта
@InBindings InBindings для импорта
@InImportFBXSettings Настройки для управления импортом.
@InImportFileName Путь к файлу fbx, из которого выполняется импорт
@InPlayer Игрок, к которому необходима привязка

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |
| `` InImportFBXSettings `` | `` UMovieSceneUserImportFBXSettings* `` | — | — |
| `` InImportFilename `` | `` FString `` | — | — |
| `` ActorContext `` | `` ALevelSequenceActor* `` | — | `` None `` |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:ImportLevelSequenceFBX ``

## `` SequencerToolsFunctionLibrary:IsEventEndpointValid ``

Проверяет допустимость конечной точки и возможность её использования для создания события сцены фильма.
@param InEndpoint Конечная точка для проверки.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEndpoint `` | `` FSequencerQuickBindingResult `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:IsEventEndpointValid ``

## `` SequencerToolsFunctionLibrary:IsRenderingMovie ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Movie Rendering.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:IsRenderingMovie ``

## `` SequencerToolsFunctionLibrary:LinkAnimSequence ``

Связывает привязку SkeletalMesh для LevelSequence с существующей последовательностью анимации.

@InSequence Последовательность, с которой устанавливается ссылка
@AnimSequence Последовательность AnimSequence, на которую устанавливается ссылка.
@ExportOption Параметры экспорта, которые следует использовать при прописывании LevelSequence.
@InBinding Привязка, на которой есть компонент skelmesh

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` ULevelSequence* `` | — | — |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExportOptions `` | `` UAnimSeqExportOption* `` | const | — |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:LinkAnimSequence ``

## `` SequencerToolsFunctionLibrary:RenderMovie ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Movie Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCaptureSettings `` | `` UMovieSceneCapture* `` | — | — |
| `` OnFinishedCallback `` | `` FOnRenderMovieStopped `` | — | — |

`` /Script/SequencerScriptingEditor.SequencerToolsFunctionLibrary:RenderMovie ``

