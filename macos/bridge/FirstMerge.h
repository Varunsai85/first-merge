// Inputs are borrowed UTF-8 strings. Release each JSON response exactly once.
char *fm_query(const char *operation, const char *root, const char *file);
void fm_free(char *response);
