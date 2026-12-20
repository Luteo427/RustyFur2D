# CustomizableObjectEditor

[Все модули](README.md)

## `` CustomizableObjectEditorFunctionLibrary:CompileCustomizableObjectSynchronously ``

НЕ ПОДДЕРЖИВАЕТСЯ. Используйте вместо этого UCustomizableObject::Compile.

    Синхронно компилирует предоставленный CustomizableObject, LogMutable будет содержать промежуточные обновления о
 ходе выполнения.

@param CustomizableObject    Компилируемый CustomizableObject

@return      Конечное состояние ECustomizableObjectCompilationState (обычно "Завершено" или "Ошибка")

Результат — `` ECustomizableObjectCompilationState ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CustomizableObject `` | `` UCustomizableObject* `` | — | — |
| `` OptimizationLevel `` | `` ECustomizableObjectOptimizationLevel `` | — | `` None `` |
| `` TextureCompression `` | `` ECustomizableObjectTextureCompression `` | — | `` Fast `` |
| `` bGatherReferences `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObjectEditor.CustomizableObjectEditorFunctionLibrary:CompileCustomizableObjectSynchronously ``

## `` CustomizableObjectEditorFunctionLibrary:NewCustomizableObject ``

Создать новый настраиваемый объект в пакете.

Результат — `` UCustomizableObject* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parameters `` | `` FNewCustomizableObjectParameters `` | out, reference, const | — |

`` /Script/CustomizableObjectEditor.CustomizableObjectEditorFunctionLibrary:NewCustomizableObject ``

## `` UpdateClassWrapper:DelegatedCallback ``

Метод, который будет назначен для обратного вызова

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObjectEditor.UpdateClassWrapper:DelegatedCallback ``

## `` UpdateClassWrapperClass:DelegatedCallback ``

Метод, который будет назначен для обратного вызова

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObjectEditor.UpdateClassWrapperClass:DelegatedCallback ``

