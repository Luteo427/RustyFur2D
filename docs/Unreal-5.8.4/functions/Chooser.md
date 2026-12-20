# Chooser

[Все модули](README.md)

## `` ChooserFunctionLibrary:AddChooserObjectInput ``

Добавить объект в контекст ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту оценки инструмента выбора
@param Object                         (вход) Добавляемый объект

`` /Script/Chooser.ChooserFunctionLibrary:AddChooserObjectInput ``

## `` ChooserFunctionLibrary:AddChooserStructInput ``

Добавить структуру в контекст ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту оценки инструмента выбора
@param Object                         (вход) Добавляемый объект

`` /Script/Chooser.ChooserFunctionLibrary:AddChooserStructInput ``

## `` ChooserFunctionLibrary:AddChooserStructInputOutput ``

Добавить структуру в контекст ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту расчёта инструмента выбора
@param Object                         (вход) Добавляемый объект

`` /Script/Chooser.ChooserFunctionLibrary:AddChooserStructInputOutput ``

## `` ChooserFunctionLibrary:EvaluateChooser ``

Рассчитывает таблицу выбора и возвращает выбранный объект UObject или null

@param ContextObject                  (вх.) Объект, из которого считываются параметры таблицы выбора
@param ChooserTable                   (вх.) Ресурс ChooserTable
@param ObjectClass                    (вх.) Ожидаемый тип итогового объекта

`` /Script/Chooser.ChooserFunctionLibrary:EvaluateChooser ``

## `` ChooserFunctionLibrary:EvaluateChooserMulti ``

Рассчитывает таблицу выбора и возвращает список всех выбранных объектов UObjects

@param ContextObject                     (вх.) Объект, из которого считываются параметры таблицы выбора
@param ChooserTable                      (вх.) Ресурс ChooserTable
@param ObjectClass                       (вх.) Ожидаемый тип итоговых объектов

`` /Script/Chooser.ChooserFunctionLibrary:EvaluateChooserMulti ``

## `` ChooserFunctionLibrary:EvaluateObjectChooserBase ``

Оценить ObjectChooserBase и вернуть выделенный UObject или нулевое значение

@param Context                        (вход) Ссылка на структуру в контексте оценки инструмента выбора
@param ObjectChooser          (вход) Экземпляр структуры, содержащий реализацию ObjectChooserBase, например EvaluateChooser или EvaluateProxyAsset
@param ObjectClass            (вход) Ожидаемый тип итогового объекта (или тип UClass, если bResultIsClass имеет значение true)
@param bResultIsClass         (вход) Возвращаемый объект представляет собой UClass, а параметр ObjectClass обозначает, подклассом чего он является

`` /Script/Chooser.ChooserFunctionLibrary:EvaluateObjectChooserBase ``

## `` ChooserFunctionLibrary:EvaluateObjectChooserBaseMulti ``

Рассчитывает таблицу выбора и возвращает все выбранные объекты UObjects

@param Context                        (вх.) Ссылка на структуру в контексте расчёта инструмента выбора
@param ObjectChooser          (вх.) Экземпляр структуры, содержащий реализацию ObjectChooserBase, например EvaluateChooser или EvaluateProxyAsset
@param ObjectClass            (вх.) Ожидаемый тип итогового объекта (или тип UClass, если bResultIsClass имеет значение true)
@param bResultIsClass         (вх.) Возвращаемый объект представляет собой UClass, а параметр ObjectClass указывает, подклассом какого класса он должен быть

`` /Script/Chooser.ChooserFunctionLibrary:EvaluateObjectChooserBaseMulti ``

## `` ChooserFunctionLibrary:GetChooserObject ``

Получить объект из контекста ChooserEvaluation по классу или интерфейсу
Экспериментальная функция: может быть удалена без предупреждения; не предназначена для использования в production

@param Context                        (вход) Ссылка на структуру контекста вычисления инструмента выбора
@param ObjectClass            (вход) Требуемый класс объекта или интерфейс

`` /Script/Chooser.ChooserFunctionLibrary:GetChooserObject ``

## `` ChooserFunctionLibrary:GetChooserObjectInput ``

Получить объект из контекста ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту оценки инструмента выбора
@param Index                          (вход) Индекс контекста, из которого нужно получить объект

`` /Script/Chooser.ChooserFunctionLibrary:GetChooserObjectInput ``

## `` ChooserFunctionLibrary:GetChooserStructOutput ``

Получить структуру в контексте ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту оценки инструмента выбора
@param Object                         (вход) Объект для добавления

`` /Script/Chooser.ChooserFunctionLibrary:GetChooserStructOutput ``

## `` ChooserFunctionLibrary:GetChooserStructOutputArray ``

Получить структуру из контекста ChooserEvaluation

@param Context                        (вход) Ссылка на структуру к контексту оценки инструмента выбора
@param Object                         (вход) Объект для добавления

`` /Script/Chooser.ChooserFunctionLibrary:GetChooserStructOutputArray ``

## `` ChooserFunctionLibrary:MakeEvaluateChooser ``

Создать структуру EvaluateChooser

@param Chooser                                (вх.) Ресурс ChooserTable для расчёта

`` /Script/Chooser.ChooserFunctionLibrary:MakeEvaluateChooser ``

