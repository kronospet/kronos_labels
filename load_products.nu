# paths & config
let base_dir = 'C:\Kronos_TI\Apps\kronos_labels'
let csv_path = ($base_dir | path join 'load_products' 'produtos.csv')
let db_path = ($base_dir | path join 'kronos_labels.db')
let dataset_name = 'produtos'

# query that gets the products
let query = "
set sqlformat csv\n
set feedback off\n
select
	pro_codpro,
	pro_descri,
	PRO_GRPROD,
	gru_descri,
	pro_tpprod,
	tpp_descri,
	PRO_UNIMED
from f_prods
join f_cadgru on gru_codigo = PRO_GRPROD
join f_tpprod on tpp_codigo = PRO_TPPROD
fetch first 10 rows only;\n
exit;"

# run the query and parse as a table (keep all fields as strings to preserve leading zeros)
let results = $query | sql -S KRONOS/LARANJA@172.20.92.10:1521/DEBX | str trim | from csv --no-infer

if ($results | is-empty) {
	error make { msg: "Oracle query returned no rows; aborting CSV export and SQLite update." }
}

# save csv to a file
mkdir ($csv_path | path dirname)
$results | save -f $csv_path

# format headers and rows to match kronos_labels.db's datasets schema (src/core/db/mod.rs)
let headers_csv = $"($results | to csv | lines | first)\n"
let rows_csv = ($results | to csv --noheaders)

# connect to sqlite and overwrite the 'produtos' dataset
if not ($db_path | path exists) {
	error make { msg: $"SQLite database not found at ($db_path). Run kronos_labels once to initialize kronos_labels.db." }
}

let db = (open $db_path)

let existing = (
	$db | query db "
		SELECT id, name
		FROM datasets
		WHERE lower(name) = lower(?)
		ORDER BY created_at ASC
		LIMIT 1
	" -p [$dataset_name]
)

if ($existing | is-empty) {
	$db | query db "
		INSERT INTO datasets (id, name, headers, rows, created_at, updated_at)
		VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
		ON CONFLICT(id) DO UPDATE SET
			name = excluded.name,
			headers = excluded.headers,
			rows = excluded.rows,
			updated_at = CURRENT_TIMESTAMP
	" -p [$dataset_name, $dataset_name, $headers_csv, $rows_csv]
	print $"Created dataset '($dataset_name)' with ($results | length) rows in ($db_path)."
} else {
	let target_id = ($existing | first | get id)
	$db | query db "
		UPDATE datasets
		SET headers = ?,
			rows = ?,
			updated_at = CURRENT_TIMESTAMP
		WHERE id = ?
	" -p [$headers_csv, $rows_csv, $target_id]
	print $"Updated dataset '($dataset_name)' (id: ($target_id)) with ($results | length) rows in ($db_path)."
}