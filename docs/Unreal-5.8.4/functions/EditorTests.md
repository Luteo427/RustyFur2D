# EditorTests

[Все модули](README.md)

## `` EditorTestsUtilityLibrary:BakeMaterialsForComponent ``

Запекает материал на месте для заданного набора компонентов статичной сетки с помощью MaterialMergeOptions

`` /Script/EditorTests.EditorTestsUtilityLibrary:BakeMaterialsForComponent ``

## `` EditorTestsUtilityLibrary:CreateProxyMesh ``

Упрощает сетки и прописывает материалы в атлас-материал для заданного набора компонентов статичной сетки, используя ProxySettings

`` /Script/EditorTests.EditorTestsUtilityLibrary:CreateProxyMesh ``

## `` EditorTestsUtilityLibrary:GetChildEditorWidgetByName ``

Находит объект UWidget, используемый редактором; используется для тестирования результатов редактирования виджетов

`` /Script/EditorTests.EditorTestsUtilityLibrary:GetChildEditorWidgetByName ``

## `` EditorTestsUtilityLibrary:GetEditorWidgetNavigationRule ``

Простая логика получения данных в UWidget::Navigation с настраиваемыми данными

`` /Script/EditorTests.EditorTestsUtilityLibrary:GetEditorWidgetNavigationRule ``

## `` EditorTestsUtilityLibrary:MergeStaticMeshComponents ``

Объединяет сетки и прописывает материалы в атлас-материал для заданного набора компонентов статичной сетки, используя MergeSettings

`` /Script/EditorTests.EditorTestsUtilityLibrary:MergeStaticMeshComponents ``

## `` EditorTestsUtilityLibrary:SetEditorWidgetNavigationRule ``

Простая функция для задания UWidget::Navigation с возможностью настройки

`` /Script/EditorTests.EditorTestsUtilityLibrary:SetEditorWidgetNavigationRule ``

## `` EditorUtilityTest:AddError ``

Ошибка добавления

`` /Script/EditorTests.EditorUtilityTest:AddError ``

## `` EditorUtilityTest:AddInfo ``

Добавить информацию

`` /Script/EditorTests.EditorUtilityTest:AddInfo ``

## `` EditorUtilityTest:AddWarning ``

Добавить предупреждение

`` /Script/EditorTests.EditorUtilityTest:AddWarning ``

## `` EditorUtilityTest:ExpectFalse ``

Добавить ошибку, если для ожидаемого условия получено значение true

`` /Script/EditorTests.EditorUtilityTest:ExpectFalse ``

## `` EditorUtilityTest:ExpectTrue ``

Добавить ошибку, если для ожидаемого условия получено значение false

`` /Script/EditorTests.EditorUtilityTest:ExpectTrue ``

## `` EditorUtilityTest:FinishPrepareTest ``

Дать команду виртуальной машине схемы начать тест (для использования в конце события подготовки теста).

`` /Script/EditorTests.EditorUtilityTest:FinishPrepareTest ``

## `` EditorUtilityTest:FinishTest ``

Сообщить виртуальной машине о завершении теста с указанием состояния.

`` /Script/EditorTests.EditorUtilityTest:FinishTest ``

## `` EditorUtilityTest:GetState ``

Получить состояние теста

`` /Script/EditorTests.EditorUtilityTest:GetState ``

## `` EditorUtilityTest:IsRunning ``

Тест выполняется

`` /Script/EditorTests.EditorUtilityTest:IsRunning ``

## `` EditorUtilityTest:PrepareTest ``

Использовать для настройки теста перед запуском. В конце необходимо вызвать FinishPrepareTest, чтобы фактически запустить тест.

`` /Script/EditorTests.EditorUtilityTest:PrepareTest ``

## `` EditorUtilityTest:ReceiveFinishedTest ``

Добавление шагов очистки, при этом вызов блокируется.

`` /Script/EditorTests.EditorUtilityTest:ReceiveFinishedTest ``

## `` EditorUtilityTest:Run ``

Точка входа редактора утилиты схемы

`` /Script/EditorTests.EditorUtilityTest:Run ``

## `` EditorUtilityTest:StartTest ``

Фактически запускает тест; по завершении теста необходимо вызвать FinishTest с состоянием, чтобы указать, что тест завершён.

`` /Script/EditorTests.EditorUtilityTest:StartTest ``

## `` JsonUtilitiesFakeClass:TestEngineCustomizedFunc ``

Описание тестовой пользовательской функции
@param SoftPath Описание мягкого пути к тесту

`` /Script/EditorTests.JsonUtilitiesFakeClass:TestEngineCustomizedFunc ``

## `` JsonUtilitiesFakeClass:TestEngineStructFunc ``

Описание тестовой функции структуры движка
@param Transform Описание преобразования параметра тестовой функции структуры движка
@return Описание возвращаемого значения тестовой функции структуры движка

`` /Script/EditorTests.JsonUtilitiesFakeClass:TestEngineStructFunc ``

## `` JsonUtilitiesFakeClass:TestFunc ``

Описание тестовой функции
@param RequiredParam Описание требуемого для теста параметра
@param OptionalParam Описание необязательного параметра теста
@param BoolParam Описание тестового логического значения
@param FloatParam Описание тестового значения с плавающей запятой
@param IntParam Описание тестового целочисленного значения
@param EnumParam Описание тестового перечисления
@param StringParam Описание тестовой строки
@param NameParam Описание тестового названия
@param ObjectParam Описание тестового объекта
@param LinearColorParam Описание тестового цвета линий
@param ColorParam Описание тестового цвета
@param RotatorParam Описание тестового вращателя
@param VectorParam Описание тестового вектора
@return Описание тестового возврата

`` /Script/EditorTests.JsonUtilitiesFakeClass:TestFunc ``

## `` JsonUtilitiesFakeClass:TestIllegalFunc ``

Описание недопустимой тестовой функции
@return Описание возвращаемого значения недопустимой тестовой функции

`` /Script/EditorTests.JsonUtilitiesFakeClass:TestIllegalFunc ``

