"""Execute the actual SQL statements from Rust using Python SQLite (not a Rust IPC test)."""
import pathlib, re, sqlite3, tempfile, unittest
ROOT=pathlib.Path(__file__).resolve().parents[1]/'src-tauri'/'src'
RUST=(ROOT/'library.rs').read_text(encoding='utf-8')
SCHEMA=(ROOT/'library.sql').read_text(encoding='utf-8')
def sql(prefix):
    return next(s for s in re.findall(r'"([^"\n]+)"',RUST) if s.startswith(prefix))
class LibrarySQL(unittest.TestCase):
    def setUp(self):
        self.conn=sqlite3.connect(':memory:');self.conn.executescript(SCHEMA)
    def tearDown(self):self.conn.close()
    def add(self, latex='x^2', title='Алгебра', history=True):
        return self.conn.execute(sql('INSERT INTO formulas('),(latex,title,'Уравнения','Тег',f'{latex}\n{title}\nУравнения\nТег'.lower(),'recognition' if history else 'manual',not history,123)).lastrowid
    def rows(self,filter='all',query='',offset=0):return self.conn.execute(sql('SELECT id,latex,title'),(filter=='trash',filter,query.strip().lower(),offset)).fetchall()
    def test_lifecycle(self):
        i=self.add();self.assertEqual(len(self.rows('history','АЛГЕБРА')),1);self.assertEqual(self.rows('saved'),[])
        for action in ['UPDATE formulas SET saved=1','UPDATE formulas SET favorite=1-favorite']:
            self.conn.execute(sql(action),(i,))
        self.assertEqual(len(self.rows('saved')),1);self.assertEqual(len(self.rows('favorite')),1)
        self.conn.execute(sql('UPDATE formulas SET deleted=1'),(i,));self.assertEqual(self.rows(),[]);self.assertEqual(len(self.rows('trash')),1)
        self.conn.execute(sql('UPDATE formulas SET deleted=0'),(i,));self.assertEqual(len(self.rows()),1)
    def test_edit_and_search(self):
        i=self.add();self.conn.execute(sql('UPDATE formulas SET latex='),('y^3','Новая','Категория','Теги','y^3 новая категория теги',999,i));self.assertEqual(self.rows('saved','НОВАЯ')[0][1],'y^3');self.assertEqual(self.rows('all','x^2'),[]);self.assertEqual(self.rows('all',"' OR 1=1 --"),[])
    def test_pagination(self):
        for _ in range(60):self.add()
        self.assertEqual(len(self.rows()),51);self.assertEqual(len(self.rows(offset=50)),10)
        self.assertEqual(self.rows()[0][0],60)
    def test_draft_and_backup(self):
        self.add();self.conn.execute(sql('INSERT INTO draft(id,data)'),('{"version":1}',));self.conn.execute(sql('INSERT INTO draft(id,data)'),('{"version":1,"latex":"x"}',));self.conn.commit()
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/'backup.sqlite3';self.conn.execute(sql('VACUUM INTO'),(str(p),))
            with sqlite3.connect(p) as c:
                self.assertEqual(c.execute('PRAGMA integrity_check').fetchone()[0],'ok');self.assertEqual(c.execute('SELECT count(*) FROM formulas').fetchone()[0],1);self.assertEqual(c.execute('SELECT data FROM draft').fetchone()[0],'{"version":1,"latex":"x"}')
            c.close()
    def test_import_duplicate(self):
        query=sql('INSERT INTO formulas(latex,title,category,tags,search_text,source,saved,favorite,created,updated) SELECT')
        args=('x^2','Название','Алгебра','тег','x^2 название алгебра тег','manual',1,1,123,124)
        self.assertEqual(self.conn.execute(query,args).rowcount,1)
        self.assertEqual(self.conn.execute(query,args).rowcount,0)
        self.assertEqual(len(self.rows('favorite')),1)
    def test_schema_and_constraints(self):
        self.assertEqual(self.conn.execute('PRAGMA user_version').fetchone()[0],1)
        with self.assertRaises(sqlite3.IntegrityError):self.add(latex='')
if __name__=='__main__':unittest.main()
