-- Quelle: Shop.dbo.F_Netto (Shop/Functions/Functions.sql:12)
-- Function
-- Hinweis: Parameter @Satz: Default-Wert entfällt, Teradata kennt keine
REPLACE FUNCTION Shop.F_Netto (p_Betrag DECIMAL(12,2), p_Satz DECIMAL(5,2)) RETURNS DECIMAL(12,2) LANGUAGE SQL CONTAINS SQL DETERMINISTIC SQL SECURITY DEFINER COLLATION INVOKER INLINE TYPE 1 RETURN ROUND(p_Betrag * 1.000000 / (1 + p_Satz * 1.000000 / 100), 2);
