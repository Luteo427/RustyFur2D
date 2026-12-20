# InputEditor

[Все модули](README.md)

## `` EnhancedInputEditorSubsystem:IsConsumingInput ``

Возвращает значение "true", если эта подсистема в настоящее время получает ввод

Результат — `` bool ``.

Категория — Input|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InputEditor.EnhancedInputEditorSubsystem:IsConsumingInput ``

## `` EnhancedInputEditorSubsystem:PopInputComponent ``

Удаляет этот компонент ввода в стеке для обработки с помощью функции отметки флажком для этой подсистемы

Результат — `` bool ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInputComponent `` | `` UInputComponent* `` | — | — |

`` /Script/InputEditor.EnhancedInputEditorSubsystem:PopInputComponent ``

## `` EnhancedInputEditorSubsystem:PushInputComponent ``

Помещает этот входной компонент в стек для обработки с помощью функции такта для этой подсистемы

Результат — `` void ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInputComponent `` | `` UInputComponent* `` | — | — |

`` /Script/InputEditor.EnhancedInputEditorSubsystem:PushInputComponent ``

## `` EnhancedInputEditorSubsystem:StartConsumingInput ``

Начать обработку сообщений о вводе в этой подсистеме. Необходимо для запуска делегатов действия ввода.

Результат — `` void ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InputEditor.EnhancedInputEditorSubsystem:StartConsumingInput ``

## `` EnhancedInputEditorSubsystem:StopConsumingInput ``

Указывает этой подсистеме прекратить подавать тактовый сигнал и использовать какие-либо входные данные. Это предотвратит вызов любых делегатов действия ввода.

Результат — `` void ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InputEditor.EnhancedInputEditorSubsystem:StopConsumingInput ``

